use super::*;
use std::collections::HashMap;

/// Clinical structures, connected in the same direction as tracer motion.
#[derive(Default)]
pub struct Connections {
    pub upstream: Vec<Id>,
    pub downstream: Vec<Id>,
    /// Named feeding artery for otherwise anonymous microvessels.
    pub territory: Option<Id>,
    ordinal: usize,
}

fn edge(graph: &mut [Connections], from: Id, to: Id) {
    if !graph[from].downstream.contains(&to) {
        graph[from].downstream.push(to);
        graph[to].upstream.push(from);
    }
}

impl Atlas {
    pub(super) fn index_routes(&mut self) {
        let mut graph: Vec<_> = (0..self.parts.len())
            .map(|_| Connections::default())
            .collect();
        // Substitute real valves and chambers for the four internal animation splines.
        for (routes, pump, outlet, atrium, inlet, next) in [
            (&self.systemic, LV, AORTIC, RA, TRICUSPID, RV),
            (&self.pulmonary, RV, PULMONIC, LA, MITRAL, LV),
        ] {
            edge(&mut graph, pump, outlet);
            edge(&mut graph, atrium, inlet);
            edge(&mut graph, inlet, next);
            for route in routes {
                let mut prev = outlet;
                let mut supply = None;
                for &id in &route[1..route.len() - 1] {
                    edge(&mut graph, prev, id);
                    let p = &self.parts[id];
                    match p.name.as_str() {
                        "Arteriole" | "Venule" | "Pulmonary arteriole" | "Pulmonary venule" => {
                            graph[id].territory = supply
                        }
                        _ if p.kind == Artery => supply = Some(id),
                        _ if p.kind == Bed && self.parts[prev].kind == Artery => {
                            graph[id].territory = supply
                        }
                        _ => (),
                    }
                    prev = id;
                }
                edge(&mut graph, prev, atrium);
            }
        }
        self.links = graph;
        // Numbers distinguish segments of the same vessel and parallel examples
        // in one bed. They are atlas identifiers, never anatomical names.
        let mut groups = HashMap::<_, Vec<Id>>::new();
        for id in 0..self.parts.len() {
            groups.entry(self.label(id, |s| s)).or_default().push(id);
        }
        for group in groups.values().filter(|g| g.len() > 1) {
            for (i, &id) in group.iter().enumerate() {
                self.links[id].ordinal = i + 1;
            }
        }
    }

    /// Keep laterality and territory separate for languages with noun agreement.
    pub fn label(&self, id: Id, translate: impl Fn(&str) -> &str) -> String {
        let p = &self.parts[id];
        let link = &self.links[id];
        let region = link
            .territory
            .map(|i| self.parts[i].name.as_str())
            .unwrap_or("");
        let mut text = [p.side, p.name.as_str(), region, p.code]
            .into_iter()
            .filter(|s| !s.is_empty())
            .map(translate)
            .collect::<Vec<_>>()
            .join(" · ");
        if link.ordinal != 0 {
            use std::fmt::Write;
            write!(text, " · #{}", link.ordinal).unwrap();
        }
        text
    }
}
