#![forbid(unsafe_code)]

//! Exercise the same scheduler, subprocess and navigation state as the UI on
//! any build host. This does not simulate native input or make paint claims.
use crate::{
    browser::{Browser, LoadRequest, LoadStatus, PageSource},
    controller::RenderController,
    frames::{CACHE_BYTES, Frames, allocation},
};
use opensequoia_engine::{DisplayList, Document};
use std::{
    thread,
    time::{Duration, Instant},
};

fn render(
    controller: &RenderController,
    browser: &mut Browser,
    request: LoadRequest,
    width: u32,
) -> Result<DisplayList, String> {
    let key = request.key;
    if !browser.is_current(key) || browser.active().source() != &request.source {
        return Err("session request does not own active page".into());
    }
    controller.submit(request, width)?;
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let replies = controller.drain();
        if !replies.is_empty() {
            if replies.len() != 1 || replies[0].key != key {
                return Err("unexpected session reply".into());
            }
            let reply = replies.into_iter().next().ok_or("missing session result")?;
            let frame = reply.result?;
            if frame.width != width
                || !browser.complete(key, Ok(()))
                || browser.active().status() != &LoadStatus::Ready
            {
                return Err("session completion mismatch".into());
            }
            return Ok(frame);
        }
        if Instant::now() >= deadline {
            return Err("session render timed out".into());
        }
        thread::sleep(Duration::from_millis(5));
    }
}

pub fn run() -> Result<(), String> {
    let controller = RenderController::new()?;
    let (mut browser, first) = Browser::new(PageSource::Welcome).map_err(|e| e.to_string())?;
    let original = first.key.tab;
    let welcome = Document::parse(include_str!("../../../fixtures/welcome.html"))
        .map_err(|e| e.to_string())?;
    let guide =
        Document::parse(include_str!("../../../fixtures/guide.html")).map_err(|e| e.to_string())?;
    let check = |b: &mut Browser, req, doc: &Document, width| {
        let frame = render(&controller, b, req, width)?;
        if frame != doc.layout(width).map_err(|e| e.to_string())? {
            return Err("rendered session content mismatch".to_owned());
        }
        Ok(())
    };
    check(&mut browser, first, &welcome, 960)?;
    let before = browser.active().request_key();
    if PageSource::from_address("https://example.invalid/").is_ok() || !browser.is_current(before) {
        return Err("remote address was accepted".into());
    }
    let source = PageSource::from_address("about:guide").map_err(|e| e.to_string())?;
    let req = browser.navigate(source).map_err(|e| e.to_string())?;
    check(&mut browser, req, &guide, 960)?;
    let req = browser.back().map_err(|e| e.to_string())?;
    check(&mut browser, req, &welcome, 64)?;
    let req = browser.new_tab().map_err(|e| e.to_string())?;
    let second = req.key.tab;
    check(&mut browser, req, &welcome, 320)?;
    browser.cycle_recent(false);
    browser.finish_cycle();
    if browser.active().id() != original || !browser.active().can_forward() {
        return Err("lost forward history on tab change".into());
    }
    let pending = browser.forward().map_err(|e| e.to_string())?;
    let stale = pending.key;
    controller.submit(pending, 960)?;
    browser.close(original).map_err(|e| e.to_string())?;
    controller.cancel(original);
    if !browser.can_restore() {
        return Err("restore unavailable".into());
    }
    let restored = browser.restore().map_err(|e| e.to_string())?;
    if browser.complete(stale, Ok(()))
        || !browser.active().can_back()
        || browser.tabs().len() != 2
        || browser.tabs()[0].id() != restored.key.tab
        || browser.tabs()[1].id() != second
        || restored.key.tab == original
        || restored.source.title() != "Guide"
        || restored.source.address() != "about:guide"
    {
        return Err("closed tab regained authority or lost history".into());
    }
    check(&mut browser, restored, &guide, 320)?;
    let req = browser.rerender().map_err(|e| e.to_string())?;
    check(&mut browser, req, &guide, 64)?;
    let req = browser.reload().map_err(|e| e.to_string())?;
    check(&mut browser, req, &guide, 960)?;
    browser.select_relative(1);
    if browser.active().id() != second {
        return Err("incorrect restored tab position".into());
    }
    browser
        .select(browser.tabs()[0].id())
        .map_err(|e| e.to_string())?;
    println!(
        "SESSION_SMOKE_OK child_rendered=1 history=1 restore=1 stale_rejected=1 widths=64,320,960"
    );
    Ok(())
}

/// Measure live layout capacities, excluding source snapshots, transient IPC,
/// allocator overhead and process memory. No document text or paths are logged.
pub fn measure(path: std::path::PathBuf) -> Result<(), String> {
    let controller = RenderController::new()?;
    let source = PageSource::Local(path);
    let (mut browser, first) = Browser::new(source.clone()).map_err(|e| e.to_string())?;
    let id = first.key.tab;
    let mut frames = Frames::default();
    let mut total = 0;
    let mut hits = 0;
    for index in 0..crate::browser::MAX_TABS {
        let req = if index == 0 {
            first.clone()
        } else {
            browser.new_tab().map_err(|e| e.to_string())?;
            browser
                .navigate(source.clone())
                .map_err(|e| e.to_string())?
        };
        let frame = render(&controller, &mut browser, req, 960)?;
        total += allocation(&frame);
        frames.insert(&browser, browser.active().id(), frame);
        if frames.bytes() > CACHE_BYTES {
            return Err("layout cache exceeded target".into());
        }
    }
    for tab in browser.tabs() {
        if frames.get(&tab.id()).is_some() {
            hits += 1;
        }
    }
    if hits == 0 || frames.get(&browser.active().id()).is_none() {
        return Err("active layout was discarded".into());
    }
    let retained = frames.bytes();
    browser.select(id).map_err(|e| e.to_string())?;
    let missing = frames.get(&id).is_none();
    if missing {
        let req = browser.rerender().map_err(|e| e.to_string())?;
        let frame = render(&controller, &mut browser, req, 960)?;
        frames.insert(&browser, id, frame);
    }
    if frames.get(&id).is_none() || frames.bytes() > CACHE_BYTES {
        return Err("layout recovery failed".into());
    }
    println!(
        "TAB_MEASURE_OK tabs={} resident_layouts={hits} all_layout_bytes={total} retained_layout_bytes={retained} first_rebuilt={missing}",
        browser.tabs().len()
    );
    Ok(())
}
