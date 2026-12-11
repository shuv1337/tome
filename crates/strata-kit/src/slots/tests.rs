// SPDX-License-Identifier: MIT

use crate::look::Look;
use crate::shape::LookParams;
use crate::theme::{Rgba8, bundled};
use crate::tokens::{self, Value};

fn length(look: &Look, name: &str) -> f32 {
    match tokens::get(look, name) {
        Ok(Value::Length(x)) => x,
        other => panic!("{name}: {other:?}"),
    }
}

#[test]
fn slot_inheritance_scaling_overrides_and_active_path_fills() {
    for (slot, source) in [
        ("collection.row.radius", "radius.md"),
        ("list.row.height", "row.list"),
        ("tabs.tab.height", "frame.bar"),
    ] {
        let mut look = Look::fallback(false);
        let before = length(&look, slot);
        let raised = length(&look, source) + 5.0;
        tokens::set(&mut look, source, Value::Length(raised)).unwrap();
        assert_eq!(length(&look, slot), before + 5.0);
        tokens::set(&mut look, slot, Value::Length(50.0)).unwrap();
        tokens::set(&mut look, source, Value::Length(10.0)).unwrap();
        assert_eq!(length(&look, slot), 50.0);
    }
    assert!(super::TOKENS.iter().all(|(id, ts)| {
        ts.iter()
            .all(|t| t.name().split('.').count() == 3 && t.name().starts_with(&format!("{id}.")))
    }));

    let mut look = Look::fallback(false);
    assert_eq!(super::scroll::hover_width(&look), None);
    tokens::set(&mut look, "scroll.bar.hover_width", Value::Length(14.0)).unwrap();
    assert_eq!(super::scroll::hover_width(&look), Some(14.0));
    tokens::set(&mut look, "scroll.bar.hover_width", Value::Length(0.0)).unwrap();
    assert_eq!(super::scroll::hover_width(&look), None);

    let mut prev_rail = 0.0;
    for text_size in [8, 13, 25, 48] {
        let l = Look::fallback(false).with_params(&LookParams {
            text_size,
            ..LookParams::default()
        });
        let (b, rail) = (super::sidebar::icon_box(&l), super::sidebar::rail_width(&l));
        assert!(b >= l.icon_size.md && b <= super::sidebar::row_height(&l) && rail > prev_rail);
        prev_rail = rail;
    }
    tokens::set(&mut look, "sidebar.row.height", Value::Length(12.0)).unwrap();
    assert_eq!(super::sidebar::icon_box(&look), 12.0);
    tokens::set(&mut look, "sidebar.rail.width", Value::Length(44.0)).unwrap();
    look.apply_params(&LookParams {
        text_size: 38,
        ..LookParams::default()
    });
    assert_eq!(super::sidebar::rail_width(&look), 44.0);

    use super::collection::{
        active_parent_fill, active_path_fill, active_path_pulse_fill, active_path_unfocused_fill,
    };
    for t in bundled().iter().step_by(7) {
        let mut l = t.look();
        // Exercise the accent-derived defaults even for themes with authored fills.
        l.slots.collection = Default::default();
        let (unf, act, par, pulse) = (
            active_path_unfocused_fill(&l),
            active_path_fill(&l),
            active_parent_fill(&l),
            active_path_pulse_fill(&l),
        );
        assert!(
            unf.a < act.a
                && act.a < par.a
                && (pulse.a + par.a * (1.0 - pulse.a) - l.kit.c.bg_accent.a * 0.52).abs() < 1e-4
        );
        let over = |a: f32| {
            let (bg, ac) = (l.kit.c.bg_base, l.kit.c.bg_accent);
            Rgba8::from_color(rune::Color {
                r: bg.r * (1.0 - a) + ac.r * a,
                g: bg.g * (1.0 - a) + ac.g * a,
                b: bg.b * (1.0 - a) + ac.b * a,
                a: 1.0,
            })
        };
        let txt = Rgba8::from_color(l.kit.c.text_base);
        assert!(
            crate::theme::contrast(txt, over(unf.a))
                >= crate::theme::contrast(txt, over(act.a)).min(4.5)
        );
    }
}

#[test]
fn chrome_sidebar_and_collection_color_slots_default_and_override() {
    let mut look = Look::fallback(true);
    assert_eq!(super::chrome::action_icon(&look), look.kit.c.icon_accent);
    assert_eq!(super::chrome::current_text(&look), look.kit.c.text_accent);
    assert_eq!(super::sidebar::row_icon(&look), look.kit.c.icon_accent);
    assert_eq!(
        super::sidebar::selected_border(&look),
        rune::Color::TRANSPARENT
    );
    assert_eq!(super::collection::entry_icon(&look), look.kit.c.icon_accent);
    assert_eq!(
        super::collection::selected_fill(&look),
        rune_kit::TableStyle::from_kit(&look.kit).selected
    );
    assert_eq!(
        super::collection::selected_border(&look),
        rune::Color::TRANSPARENT
    );
    assert_eq!(super::collection::hover_fill(&look), look.kit.c.hover);
    assert_eq!(super::list::metadata_text(&look), look.kit.c.text_base);
    assert_eq!(
        super::columns::header_inactive_title(&look),
        super::columns::fade(
            &look,
            look.kit.c.bg_accent,
            super::columns::header_title_opacity(&look),
        )
    );

    let custom = crate::theme::Rgba8::parse("#7c8aa0").expect("hex").color();
    for name in [
        "chrome.action.icon",
        "chrome.current.text",
        "sidebar.row.icon",
        "sidebar.selected.border",
        "collection.entry.icon",
        "collection.selected.fill",
        "collection.selected.border",
        "collection.hover.fill",
        "columns.header.inactive_title",
        "list.metadata.text",
    ] {
        tokens::set(&mut look, name, Value::Color(custom)).expect("set color slot");
        assert_eq!(tokens::get(&look, name).expect("get"), Value::Color(custom));
    }
    assert_eq!(super::chrome::action_icon(&look), custom);
    assert_eq!(super::chrome::current_text(&look), custom);
    assert_eq!(super::sidebar::row_icon(&look), custom);
    assert_eq!(super::sidebar::selected_border(&look), custom);
    assert_eq!(super::collection::entry_icon(&look), custom);
    assert_eq!(super::collection::selected_fill(&look), custom);
    assert_eq!(super::collection::selected_border(&look), custom);
    assert_eq!(super::collection::hover_fill(&look), custom);
    assert_eq!(super::columns::header_inactive_title(&look), custom);
    assert_eq!(super::list::metadata_text(&look), custom);
}
