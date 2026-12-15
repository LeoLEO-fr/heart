//! Search the complete atlas, including microvascular examples, on desktop and mobile.
use super::*;
use crate::locale::{self, Language};

#[derive(Default)]
pub(super) struct Directory {
    open: bool,
    query: String,
    locale: Option<Language>,
    entries: Vec<(Id, String, String)>,
    page: usize,
}

fn matches_query(text: &str, query: &str) -> bool {
    query.split_whitespace().all(|word| text.contains(word))
}

impl Directory {
    fn index(&mut self, a: &an::Atlas) {
        if self.locale == Some(locale::current()) {
            return;
        }
        self.locale = Some(locale::current());
        self.entries = a
            .parts
            .iter()
            .enumerate()
            .filter(|(_, p)| p.kind != Kind::Transit)
            .map(|(id, p)| {
                let name = a.label(id, tr);
                let english = a.label(id, |s| s);
                let latin = locale::vessel(&p.name).map_or("", |t| t.latin);
                let alias = match p.name.as_str() {
                    "Anterior interventricular artery" => "LAD left anterior descending",
                    "Posterior interventricular artery" => "PDA posterior descending",
                    "Circumflex artery" => "LCx",
                    "Celiac trunk" => "coeliac",
                    "Fibular artery" => "peroneal",
                    "Great saphenous vein" => "GSV",
                    "Small saphenous vein" => "SSV",
                    "Left coronary artery" => "LCA",
                    "Right coronary artery" => "RCA",
                    _ => "",
                };
                let search = format!("{name} {english} {latin} {alias}").to_lowercase();
                (id, name, search)
            })
            .collect();
        // Direct matches for named structures precede their numerous microvessels.
        self.entries
            .sort_by_cached_key(|(id, name, _)| (a.links[*id].territory.is_some(), name.clone()));
    }

    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        a: &an::Atlas,
        selected: &mut Id,
        width: f32,
        micro: bool,
    ) {
        let label = a.label(*selected, tr);
        let color = palette();
        if ui
            .add(
                Button::new(
                    RichText::new(format!("{label}  ▾"))
                        .size(SECTION)
                        .color(color.text),
                )
                .wrap()
                .min_size(vec2(width, 30.)),
            )
            .on_hover_text(tr("Search anatomy"))
            .clicked()
        {
            self.open = !self.open;
            self.page = 0;
        }
        let p = &a.parts[*selected];
        if let Some(term) = locale::vessel(&p.name)
            && term.latin != tr(&p.name)
        {
            ui.label(
                RichText::new(term.latin)
                    .italics()
                    .size(BODY)
                    .color(color.muted),
            );
        }
        if !self.open {
            return;
        }
        self.index(a);
        if ui
            .add(
                TextEdit::singleline(&mut self.query)
                    .desired_width(width)
                    .hint_text(tr("Name or Latin term")),
            )
            .changed()
        {
            self.page = 0;
        }
        let query = self.query.to_lowercase();
        let hits: Vec<_> = self
            .entries
            .iter()
            .filter(|(id, _, text)| {
                (!micro || a.parts[*id].vessel()) && matches_query(text, &query)
            })
            .collect();
        if hits.is_empty() {
            ui.label(tr("No matches"));
            return;
        }
        const PAGE: usize = 6;
        let pages = hits.len().div_ceil(PAGE);
        self.page = self.page.min(pages - 1);
        ui.horizontal(|ui| {
            if ui.add_enabled(self.page > 0, Button::new(" ← ")).clicked() {
                self.page -= 1;
            }
            ui.label(format!("{} / {}", self.page + 1, pages));
            if ui
                .add_enabled(self.page + 1 < pages, Button::new(" → "))
                .clicked()
            {
                self.page += 1;
            }
        });
        for (id, name, _) in hits.into_iter().skip(self.page * PAGE).take(PAGE) {
            if ui
                .add(
                    Button::new(name.as_str())
                        .wrap()
                        .selected(*selected == *id)
                        .min_size(vec2(width, 26.)),
                )
                .clicked()
            {
                *selected = *id;
                self.open = false;
                self.query.clear();
            }
        }
        ui.separator();
    }
}

pub(super) fn connections(ui: &mut Ui, a: &an::Atlas, selected: &mut Id) {
    let links = &a.links[*selected];
    for (heading, neighbors) in [
        ("Blood enters from", &links.upstream),
        ("Blood flows to", &links.downstream),
    ] {
        if neighbors.is_empty() {
            continue;
        }
        ui.add_space(4.);
        ui.label(RichText::new(tr(heading)).size(BODY).strong());
        for &id in neighbors {
            if ui.link(a.label(id, tr)).clicked() {
                *selected = id;
            }
        }
    }
}

#[test]
fn atlas_search_includes_both_sides_latin_and_clinical_aliases() {
    let a = an::Atlas::build();
    let mut directory = Directory::default();
    directory.index(&a);
    let lookup = |query: &str| {
        directory
            .entries
            .iter()
            .find(|(_, _, text)| matches_query(text, query))
            .unwrap()
            .0
    };
    for side in ["right", "left"] {
        let id = lookup(&format!("{side} arteria radialis"));
        assert_eq!(a.parts[id].name, "Radial artery");
        assert_eq!(a.parts[id].side.to_lowercase(), side);
    }
    assert_eq!(
        lookup("vena portae"),
        a.unique("Hepatic portal vein").unwrap()
    );
    assert_eq!(
        lookup("lad"),
        a.unique("Anterior interventricular artery").unwrap()
    );
    assert_eq!(
        directory.entries.len(),
        a.parts.iter().filter(|p| p.kind != Kind::Transit).count()
    );
}
