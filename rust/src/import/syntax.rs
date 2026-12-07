//! Text I/O for the graph-defined chart parser.

use std::collections::BTreeSet;

use serde_json::{json, Value};

use super::{import, names::lexical_name, text::tokens, Format, Options};
use crate::kernel::bisimulation::Verdict;
use crate::kernel::network::{parse_term, property_of};
use crate::kernel::prover::Belnap;
use crate::kernel::rules::Stop;
use crate::kernel::{Network, Term};

pub(super) fn parse(
    mut network: Network,
    context: &str,
    text: &str,
    keep_case: bool,
    imports: &[Value],
) -> Result<Value, String> {
    if network.with_property(&Term::name("start")).next().is_none() {
        return Err("the grammar network needs a `start` category".to_owned());
    }
    let mut options = Options::named(context);
    options.keep_case = keep_case;
    let document = import(Format::Text, text, &options).map_err(|error| error.to_string())?;
    let shape = Term::name("shape");
    for (_, link) in &document.links {
        // Token shapes describe shared vocabulary. The other links describe
        // this input's own lines and positions, which must be fresh.
        if property_of(link) != Some(&shape) && network.with_source(&link.source).next().is_some() {
            return Err(format!(
                "the input position or segment `{}` already exists. Choose a fresh `context`",
                link.source
            ));
        }
    }
    let begins = Term::name("begins");
    let mut segments = Vec::new();
    for (name, link) in document.links {
        if property_of(&link) == Some(&begins) {
            segments.push(link.source.clone());
        }
        network.insert(link, &name);
    }

    let closure = network.saturate(network.bounds());
    let complete = closure.stop == Stop::FixedPoint && closure.truncated == 0;
    let parse = Term::name("parse");
    let mut verdict = if complete {
        Verdict::Proven
    } else {
        Verdict::Unknown
    };
    let mut lines = Vec::new();
    for segment in segments {
        let mut proven = false;
        let mut readings = Vec::new();
        let mut seen = BTreeSet::new();
        for fact in closure.network.with_source(&segment) {
            let link = &fact.duplet;
            if property_of(link) != Some(&parse) || !link.is_ground() {
                continue;
            }
            let Term::Pair(_, tree) = &link.target else {
                continue;
            };
            if !seen.insert(tree) {
                continue;
            }
            let proof = closure.prove(link);
            proven |= proof.verdict == Verdict::Proven;
            readings.push(json!({
                "tree": tree.to_string(),
                "verdict": proof.verdict.as_str(),
                "reason": proof.reason,
                "trace": proof.trace,
            }));
        }
        let (line_verdict, reason) = if proven {
            (Verdict::Proven, "derived")
        } else if !complete {
            (Verdict::Unknown, "resource-bound")
        } else if readings.is_empty() {
            (
                Belnap::Neither.verdict(closure.network.foundation()),
                "not-derivable-within-axioms",
            )
        } else {
            (Verdict::Unknown, "unresolved-readings")
        };
        if line_verdict == Verdict::Refuted || verdict == Verdict::Proven {
            verdict = line_verdict;
        }
        lines.push(json!({
            "segment": segment.as_name(),
            "verdict": line_verdict.as_str(),
            "reason": reason,
            "readings": readings,
        }));
    }
    Ok(json!({
        "ok": true,
        "foundation": closure.network.foundation().name(),
        "complete": complete,
        "verdict": verdict.as_str(),
        "lines": lines,
        "imports": imports,
    }))
}

/// Read the left-nested chart tree `(category child...)`, retaining the
/// token name only at a lexical leaf `(category token)`.
fn leaves<'a>(tree: &'a Term, out: &mut Vec<&'a str>) -> Result<(), &'static str> {
    let items = tree.flatten_list();
    let [Term::Name(_), children @ ..] = items.as_slice() else {
        return Err("each parse tree node needs a category name");
    };
    match children {
        [Term::Name(token)] => {
            let surface = token
                .strip_prefix('\\')
                .filter(|surface| surface.starts_with(['\\', '$']))
                .unwrap_or(token);
            if lexical_name(surface).as_name() != Some(token)
                || tokens(surface).as_slice() != [surface]
                || surface.is_empty()
            {
                return Err("a lexical leaf needs exactly one importer token");
            }
            out.push(surface);
        }
        [_, ..] if children.iter().all(|term| matches!(term, Term::Pair(..))) => {
            for child in children {
                leaves(child, out)?;
            }
        }
        _ => return Err("a parse tree node needs one token or child trees"),
    }
    Ok(())
}

pub(super) fn emit(tree: &str) -> Result<Value, String> {
    let tree = parse_term(tree).map_err(|error| error.to_string())?;
    if !tree.is_ground() {
        return Err("emission needs a ground parse tree".to_owned());
    }
    let mut words = Vec::new();
    leaves(&tree, &mut words)?;
    let mut text = words.join(" ");
    // At the start of a document the importer treats this code point as
    // the encoding marker. A leading space keeps a lexical occurrence.
    if text.starts_with('\u{feff}') {
        text.insert(0, ' ');
    }
    // Whitespace usually delimits tokens. A standalone combining mark can
    // attach to it, so verify the finished serialization as well.
    if tokens(&text) != words {
        return Err("the emitted text would change the token boundaries".to_owned());
    }
    Ok(json!({ "ok": true, "text": text, "tokens": words }))
}
