//! Print the directed circulation in CSV format. IDs correspond to the current build.
use anatomy::{Atlas, Id, vessel};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let a = Atlas::build();
    let mut csv = io::BufWriter::new(io::stdout().lock());
    writeln!(
        csv,
        "ID,Structure,Type,Latin term,Russian term,Greek term,Upstream IDs,Downstream IDs"
    )?;
    let list = |ids: &[Id]| ids.iter().map(Id::to_string).collect::<Vec<_>>().join(" ");
    for (id, p) in a.parts.iter().enumerate() {
        let edges = &a.links[id];
        if edges.upstream.is_empty() {
            continue;
        }
        let (latin, ru, el) =
            vessel(&p.name).map_or(("", "", ""), |t| (t.latin, t.russian, t.greek));
        writeln!(
            csv,
            "{id},\"{}\",{:?},\"{}\",\"{}\",\"{}\",\"{}\",\"{}\"",
            a.label(id, |s| s),
            p.kind,
            latin,
            ru,
            el,
            list(&edges.upstream),
            list(&edges.downstream)
        )?;
    }
    csv.flush()
}
