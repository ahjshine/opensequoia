//! Exercise the author cascade through parsed documents and their actual display lists.
use opensequoia_engine::{Color, Diagnostic, DisplayItem, Document, FillRect, TextRun};

const RED: Color = Color { r: 255, g: 0, b: 0 };
const BLUE: Color = Color { r: 0, g: 0, b: 255 };

fn render(html: &str, skipped: usize) -> (Vec<TextRun>, Vec<FillRect>) {
    let doc = Document::parse(html).unwrap();
    assert_eq!(doc.unsupported_css_declarations(), skipped);
    assert_eq!(
        doc.diagnostics().contains(&Diagnostic::UnsupportedCss),
        skipped != 0
    );
    let mut runs = Vec::new();
    let mut fills = Vec::new();
    for item in doc.layout(640).unwrap().items {
        match item {
            DisplayItem::Text(run) => runs.push(run),
            DisplayItem::Fill(rect) => fills.push(rect),
        }
    }
    (runs, fills)
}

#[test]
fn rgb_syntax_reaches_text_background_and_border_in_any_position() {
    for border in [
        "rgb(0, 0, 255) 2px solid",
        "2px RGB(0 0 255) solid",
        "2px solid rgb(0%, 0%, 100%)",
    ] {
        let (runs, fills) = render(
            &format!(
                "<style>p{{color:RGB(255, 0, 0);background:rgb(100% 50% 0);border:{border}}}</style><p>sample</p>"
            ),
            0,
        );
        assert_eq!(runs[0].color, RED);
        assert_eq!(runs[0].x, 18);
        assert_eq!(fills.len(), 5);
        assert_eq!(
            fills[0].color,
            Color {
                r: 255,
                g: 128,
                b: 0
            }
        );
        assert!(fills[1..].iter().all(|edge| edge.color == BLUE));
    }
}

#[test]
fn invalid_rgb_is_counted_once_without_partial_border_or_color_changes() {
    for invalid in [
        "rgb(1,2)",
        "rgb(1 2 3 4)",
        "rgb(0,0,256)",
        "rgb(1,-1,1)",
        "rgb(0,0,101%)",
        "rgb(1,2,3%)",
        "rgb(1,2 3)",
        "rgb(1 2 3 / 1)",
        "rgb(0,0,)",
        "rgb(1 2 3",
        "rgb(1 2 3)solid",
        "rgb(0,0,🌲)",
        "rgb(1/**/2,0,0)",
        "rgb(1.5 2 3)",
        "rgb(1 2 var(--b))",
        "rgb(0,0,0) rgb(1,1,1)",
    ] {
        let (runs, fills) = render(
            &format!(
                "<p style='color:red;color:{invalid};border:3px {invalid};background:{invalid}'>test</p>"
            ),
            3,
        );
        assert_eq!(runs[0].color, RED, "{invalid}");
        assert_eq!(runs[0].x, 16, "{invalid}");
        assert!(fills.is_empty(), "{invalid}");
    }
}

#[test]
fn universal_is_zero_specificity_with_optional_class_or_id() {
    let (runs, _) = render(
        "<style>p {color:red} p.note {color:red} *.note {color:blue}
         *#target {color:blue} * {color:red} * {color:blue} div, * {font-size:19px}</style>
         <p class=note>compound</p><p>plain</p><p id=target>target</p><b>bold</b>",
        0,
    );
    assert_eq!(
        runs.iter().map(|r| r.color).collect::<Vec<_>>(),
        [RED, RED, BLUE, BLUE]
    );
    assert!(runs.iter().all(|r| r.font_size == 19));
}

#[test]
fn stars_cannot_introduce_invalid_types_or_combinators() {
    let (runs, _) = render(
        "<style>p{color:red}*p{color:blue}**{color:blue}* .note{color:blue}p*{color:blue}</style>
         <p class=note>ok</p>",
        4,
    );
    assert_eq!(runs[0].color, RED);
}

#[test]
fn important_precedes_inline_normal_then_uses_specificity_and_source_order() {
    let (runs, _) = render(
        "<style>#target{color:red!important} p{color:red ! IMPORTANT}</style>
         <style>p{color:blue !/* gap */important; font-size:20px}</style>
         <p id=target style='color:blue;font-size:21px'>id</p>
         <p style='color:red'>sheet</p>
         <p style='color:blue!important;color:red!important;color:blue'>inline</p>",
        0,
    );
    assert_eq!(
        runs.iter().map(|r| r.color).collect::<Vec<_>>(),
        [RED, BLUE, RED]
    );
    assert_eq!(
        runs.iter().map(|r| r.font_size).collect::<Vec<_>>(),
        [21, 20, 20]
    );
}

#[test]
fn importance_is_per_expanded_longhand_and_background_none_is_a_real_value() {
    let (runs, fills) = render(
        "<style>p{margin-left:8px!important; padding:2px!important; border-color:blue!important;
             background:red} .note{background:none!important;padding-left:4px!important}</style>
         <p class=note style='margin:1px;padding:20px;border:3px solid red;background:blue'>read</p>",
        0,
    );
    assert_eq!(runs[0].x, 16 + 8 + 4 + 3);
    assert_eq!(runs[0].y, 16 + 1 + 2 + 3);
    assert_eq!(fills.len(), 4);
    assert!(fills.iter().all(|edge| edge.color == BLUE));
}

#[test]
fn display_important_hides_subtree_but_inherited_color_has_no_priority() {
    let (runs, _) = render(
        "<style>p{color:red!important}b{color:blue}.hide{display:none!important}</style>
         <p class=hide style='display:block'>hidden</p><p>parent <b>child</b></p>",
        0,
    );
    assert_eq!(runs.len(), 2);
    assert_eq!(runs[0].color, RED);
    assert_eq!(runs[1].color, BLUE);
}

#[test]
fn bad_priorities_are_counted_and_cannot_overwrite_earlier_declarations() {
    let (runs, _) = render(
        "<p style='color:red;color:blue !!important;color:blue!important!important;
         color:blue !urgent;color:blue!important extra;color:!important;
         color:blue!;color:blue!imp/**/ortant;font-size:257px!important'>keep</p>",
        8,
    );
    assert_eq!(runs[0].color, RED);
    assert_eq!(runs[0].font_size, 16);
}

#[test]
fn oversized_rgb_component_stays_bounded_and_later_rules_still_apply() {
    let (runs, _) = render(
        &format!(
            "<style>p{{color:rgb(0 0 {})!important;color:red}}</style><p>read</p>",
            "9".repeat(250_000)
        ),
        1,
    );
    assert_eq!(runs[0].color, RED);
}

#[test]
fn selector_lists_take_the_most_specific_match_even_after_an_early_star() {
    let (runs, _) = render(
        "<style>*,#lead {color:red!important}p {color:blue!important}</style>
         <p id=lead>target</p><p>other</p>",
        0,
    );
    assert_eq!(runs[0].color, RED);
    assert_eq!(runs[1].color, BLUE);
}

#[test]
fn clearing_background_works_between_rules_and_rejects_invalid_longhand() {
    let (runs, fills) = render(
        "<style>p {background-color:rgb(255,0,0)}.clear {background:none}</style>
         <p class=clear>clear</p><p style='background-color:none'>keep</p>",
        1,
    );
    assert_eq!(fills.len(), 1);
    assert_eq!(fills[0].color, RED);
    assert_eq!(fills[0].y, runs[1].y);
}

#[test]
fn important_longhands_survive_a_later_shorthand_in_one_block() {
    let (runs, fills) = render(
        "<p style='padding-left:6px!important;padding:1px;
         border-color:rgb(0 0 255)!important;border:2px solid red'>read</p>",
        0,
    );
    assert_eq!((runs[0].x, runs[0].y), (24, 19));
    assert_eq!(fills.len(), 4);
    assert!(fills.iter().all(|edge| edge.color == BLUE));
}

#[test]
fn oversized_selector_list_is_rejected_as_a_unit_before_matching() {
    // The leading p would override the first rule if the list were truncated.
    let oversized = "x,".repeat(100_000);
    let (runs, _) = render(
        &format!(
            "<style>p{{color:red}}p,{oversized}x{{color:blue!important}}
             p{{font-size:21px}}</style><p>keep</p>"
        ),
        1,
    );
    assert_eq!(runs[0].color, RED);
    assert_eq!(runs[0].font_size, 21);
}

#[test]
fn selector_budget_spans_sheets_and_accepts_an_exact_fit_after_overflow() {
    let prefix = "x,".repeat(4094);
    let (runs, _) = render(
        &format!(
            "<style>{prefix}p{{color:red}}</style>
             <style>p,b{{color:blue}}p{{font-size:21px}}</style>
             <style>p{{color:blue}}</style><p>keep</p>"
        ),
        2,
    );
    assert_eq!(runs[0].color, RED);
    assert_eq!(runs[0].font_size, 21);
}
