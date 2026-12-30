//! Prints every graph the resolver builds as tab-separated lines, so it can be
//! compared with upstream's own builder in any language:
//!
//! ```text
//! N  <file stem>  <name>  <node type>
//! E  <file stem>  <source>  <target>  <predicate>  <description>  <causal link type>
//! ```
//!
//! Usage: `cargo run --release --example graph_dump -- <dismech>/kb/disorders`

use std::io::Write;

use dismech_bake::{graph::build_causal_graph, model::parse_disorder_raw};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = std::env::args().nth(1).ok_or("usage: graph_dump <dir>")?;
    let mut files: Vec<_> = std::fs::read_dir(dir)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "yaml"))
        .collect();
    files.sort();
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    let clean = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    for path in files {
        let stem = path.file_stem().unwrap_or_default().to_string_lossy();
        let graph = build_causal_graph(&parse_disorder_raw(&std::fs::read(&path)?)?);
        for (name, node) in &graph.nodes {
            writeln!(
                out,
                "N\t{stem}\t{}\t{}",
                clean(name),
                node.node_type.as_str()
            )?;
        }
        for e in &graph.edges {
            writeln!(
                out,
                "E\t{stem}\t{}\t{}\t{}\t{}\t{}",
                clean(&e.source),
                clean(&e.target),
                e.predicate,
                clean(e.description.as_deref().unwrap_or("")),
                e.causal_link_type.as_deref().unwrap_or("")
            )?;
        }
    }
    Ok(())
}
