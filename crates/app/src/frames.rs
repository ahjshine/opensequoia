#![forbid(unsafe_code)]

//! Bound the UI's retained layouts, independently of IPC and source limits.
//! An evicted tab keeps its navigation, scroll and controller HTML snapshot.
//! Selecting it asks the renderer for a new layout without rereading the file.

use crate::browser::{Browser, TabId};
use opensequoia_engine::{DisplayItem, DisplayList};
use std::{collections::BTreeMap, rc::Rc};

pub const CACHE_BYTES: usize = 8 * 1024 * 1024;

pub fn allocation(display: &DisplayList) -> usize {
    let items = display.items.capacity() * size_of::<DisplayItem>();
    items
        + display
            .items
            .iter()
            .map(|item| match item {
                DisplayItem::Text(run) => run.text.capacity(),
                DisplayItem::Fill(_) => 0,
            })
            .sum::<usize>()
}

#[derive(Default)]
pub struct Frames {
    entries: BTreeMap<TabId, (Rc<DisplayList>, usize)>,
    bytes: usize,
}

impl Frames {
    pub fn get(&self, id: &TabId) -> Option<&Rc<DisplayList>> {
        self.entries.get(id).map(|(frame, _)| frame)
    }

    pub fn bytes(&self) -> usize {
        self.bytes
    }

    pub fn remove(&mut self, id: &TabId) {
        if let Some((_, size)) = self.entries.remove(id) {
            self.bytes -= size;
        }
    }

    pub fn insert(&mut self, browser: &Browser, id: TabId, frame: DisplayList) {
        self.remove(&id);
        let size = allocation(&frame);
        self.entries.insert(id, (Rc::new(frame), size));
        self.bytes += size;
        // Active content must remain drawable even if a future wire version
        // permits one layout larger than the retention target.
        for victim in browser.recent().iter().skip(1).rev() {
            if self.bytes() <= CACHE_BYTES {
                break;
            }
            self.remove(victim);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::browser::PageSource;

    #[test]
    fn late_background_frame_cannot_evict_active_or_more_recent_content() {
        let (mut browser, first) = Browser::new(PageSource::Welcome).unwrap();
        let second = browser.new_tab().unwrap().key.tab;
        let third = browser.new_tab().unwrap().key.tab;
        browser.select(first.key.tab).unwrap();
        let mut frames = Frames::default();
        let layout = || DisplayList {
            width: 960,
            height: 24,
            items: Vec::with_capacity(CACHE_BYTES / 3 / size_of::<DisplayItem>() + 1),
        };
        frames.insert(&browser, first.key.tab, layout());
        frames.insert(&browser, third, layout());
        frames.insert(&browser, second, layout());
        assert!(frames.get(&second).is_none());
        assert!(frames.get(&first.key.tab).is_some());
        assert!(frames.get(&third).is_some());
        assert!(frames.bytes() <= CACHE_BYTES);
        frames.insert(&browser, third, layout());
        frames.remove(&third);
        frames.remove(&first.key.tab);
        assert_eq!(frames.bytes(), 0);
    }
}
