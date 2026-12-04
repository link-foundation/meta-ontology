//! A structural interchange for JSON documents, including translator reports.
//! Spelling is stored as UTF-8 data. Identity and decoding survive link renaming.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use serde_json::{json, Map, Value};

use super::graph::{Graph, Id, Poles};
use super::{invalid, MAX_LINKS};
use crate::kernel::network::KernelError;

const TAGS: [&str; 7] = ["zero", "one", "null", "number", "string", "array", "object"];
const MAX_DEPTH: usize = 48;

struct Format {
    nil: Id,
    tags: [Id; TAGS.len()],
}

struct Writer {
    names: Vec<String>,
    poles: Vec<Poles>,
    index: BTreeMap<Poles, Id>,
    format: Format,
}

impl Writer {
    fn new() -> Result<Self, KernelError> {
        let mut writer = Self {
            names: vec!["type".into(), "first-form".into()],
            poles: vec![[0, 0], [1, 0]],
            index: BTreeMap::from([([0, 0], 0), ([1, 0], 1)]),
            format: Format {
                nil: 0,
                tags: [0; TAGS.len()],
            },
        };
        let mut previous = 1;
        for (i, tag) in TAGS.into_iter().enumerate() {
            previous = writer.intern([0, previous])?;
            tag.clone_into(&mut writer.names[previous]);
            writer.format.tags[i] = previous;
        }
        Ok(writer)
    }

    fn intern(&mut self, poles: Poles) -> Result<Id, KernelError> {
        if let Some(&known) = self.index.get(&poles) {
            return Ok(known);
        }
        let id = self.poles.len();
        if id == MAX_LINKS {
            return Err(invalid("RESOURCE_LIMIT: document links"));
        }
        self.poles.push(poles);
        self.names.push(format!("link-{id}"));
        self.index.insert(poles, id);
        Ok(id)
    }

    fn text(&mut self, text: &str, work: &mut usize) -> Result<Id, KernelError> {
        let mut list = self.format.nil;
        for byte in text.bytes().rev() {
            tick(work)?;
            // Each byte is a list of exactly eight bits, most significant first.
            let mut bits = self.format.nil;
            for position in 0..8 {
                let bit = usize::from((byte >> position) & 1);
                bits = self.intern([self.format.tags[bit], bits])?;
            }
            list = self.intern([bits, list])?;
        }
        Ok(list)
    }

    fn write(&mut self, value: &Value, work: &mut usize, depth: usize) -> Result<Id, KernelError> {
        descend(depth, work)?;
        let nil = self.format.nil;
        let [zero, one, null, number, string, array, object] = self.format.tags;
        let pair = match value {
            Value::Null => [null, nil],
            Value::Bool(v) => [if *v { one } else { zero }, nil],
            Value::Number(v) => [number, self.text(&v.to_string(), work)?],
            Value::String(v) => [string, self.text(v, work)?],
            Value::Array(values) => {
                let mut tail = nil;
                for child in values.iter().rev() {
                    let child = self.write(child, work, depth + 1)?;
                    tail = self.intern([child, tail])?;
                }
                [array, tail]
            }
            Value::Object(entries) => {
                let entries: BTreeMap<_, _> = entries.iter().collect();
                let mut tail = nil;
                for (key, value) in entries.iter().rev() {
                    let key = self.text(key, work)?;
                    let value = self.write(value, work, depth + 1)?;
                    let entry = self.intern([key, value])?;
                    tail = self.intern([entry, tail])?;
                }
                [object, tail]
            }
        };
        self.intern(pair)
    }
}

struct Reader<'a> {
    poles: &'a [Poles],
    format: Format,
}

impl<'a> Reader<'a> {
    fn new(graph: &'a Graph, nil: Id) -> Result<Self, KernelError> {
        let poles = &graph.poles;
        let invalid_basis = || invalid("INVALID_DOCUMENT: invalid tag basis");
        if poles[nil] != [nil, nil] {
            return Err(invalid_basis());
        }
        let mut first_forms = poles
            .iter()
            .enumerate()
            .filter_map(|(id, &ends)| (id != nil && ends == [id, nil]).then_some(id));
        let mut previous = first_forms.next().ok_or_else(invalid_basis)?;
        if first_forms.next().is_some() {
            return Err(invalid_basis());
        }
        let index: BTreeMap<_, _> = poles.iter().copied().zip(0..).collect();
        if index.len() != poles.len() {
            return Err(invalid_basis());
        }
        let mut tags = [nil; TAGS.len()];
        for tag in &mut tags {
            previous = *index.get(&[nil, previous]).ok_or_else(invalid_basis)?;
            *tag = previous;
        }
        Ok(Self {
            poles,
            format: Format { nil, tags },
        })
    }

    fn list(
        &self,
        mut id: Id,
        work: &mut usize,
        mut item: impl FnMut(Id, &mut usize) -> Result<(), KernelError>,
    ) -> Result<(), KernelError> {
        let mut seen = BTreeSet::new();
        while id != self.format.nil {
            tick(work)?;
            if !seen.insert(id) {
                return Err(invalid("INVALID_DOCUMENT: cyclic list"));
            }
            let [value, next] = self.poles[id];
            item(value, work)?;
            id = next;
        }
        Ok(())
    }

    fn text(&self, id: Id, work: &mut usize) -> Result<String, KernelError> {
        let [zero, one, ..] = self.format.tags;
        let mut bytes = Vec::new();
        self.list(id, work, |mut bits, _| {
            let mut byte = 0;
            for _ in 0..8 {
                if bits == self.format.nil {
                    return Err(invalid("INVALID_DOCUMENT: short octet"));
                }
                let [bit, tail] = self.poles[bits];
                byte <<= 1;
                if bit == one {
                    byte |= 1;
                } else if bit != zero {
                    return Err(invalid("INVALID_DOCUMENT: unknown bit"));
                }
                bits = tail;
            }
            if bits != self.format.nil {
                return Err(invalid("INVALID_DOCUMENT: overlong octet"));
            }
            bytes.push(byte);
            Ok(())
        })?;
        String::from_utf8(bytes).map_err(|error| invalid(format!("INVALID_DOCUMENT: {error}")))
    }

    fn read(&self, id: Id, work: &mut usize, depth: usize) -> Result<Value, KernelError> {
        descend(depth, work)?;
        let [tag, child] = self.poles[id];
        let [zero, one, null, number, string, array, object] = self.format.tags;
        if tag == null && child == self.format.nil {
            Ok(Value::Null)
        } else if [zero, one].contains(&tag) && child == self.format.nil {
            Ok(Value::Bool(tag == one))
        } else if tag == number {
            let value = self
                .text(child, work)?
                .parse()
                .map_err(|error| invalid(format!("INVALID_DOCUMENT: bad number: {error}")))?;
            Ok(Value::Number(value))
        } else if tag == string {
            Ok(Value::String(self.text(child, work)?))
        } else if tag == array {
            let mut values = Vec::new();
            self.list(child, work, |id, work| {
                values.push(self.read(id, work, depth + 1)?);
                Ok(())
            })?;
            Ok(Value::Array(values))
        } else if tag == object {
            let mut entries = Map::new();
            self.list(child, work, |id, work| {
                let [key, value] = self.poles[id];
                let key = self.text(key, work)?;
                let value = self.read(value, work, depth + 1)?;
                if entries.insert(key, value).is_some() {
                    return Err(invalid("INVALID_DOCUMENT: duplicate object key"));
                }
                Ok(())
            })?;
            Ok(Value::Object(entries))
        } else {
            Err(invalid("INVALID_DOCUMENT: invalid value tag or payload"))
        }
    }
}

fn tick(work: &mut usize) -> Result<(), KernelError> {
    *work = work
        .checked_sub(1)
        .ok_or_else(|| invalid("RESOURCE_LIMIT: document work"))?;
    Ok(())
}

fn descend(depth: usize, work: &mut usize) -> Result<(), KernelError> {
    if depth == MAX_DEPTH {
        return Err(invalid("RESOURCE_LIMIT: document depth"));
    }
    tick(work)
}

pub(super) fn encode(value: &Value, mut work: usize) -> Result<Value, KernelError> {
    let mut writer = Writer::new()?;
    let payload = writer.write(value, &mut work, 0)?;
    let entry = writer.intern([writer.format.nil, payload])?;
    // The entry can itself already occupy a structurally interned link.
    let entry_name = &writer.names[entry];
    let mut text = String::new();
    for (name, &[a, b]) in writer.names.iter().zip(&writer.poles) {
        let _ = writeln!(text, "{name}: {} {}", writer.names[a], writer.names[b]);
    }
    Ok(json!({ "network": text, "entry": entry_name, "links": writer.poles.len() }))
}

pub(super) fn decode(graph: &Graph, entry: Id, mut work: usize) -> Result<Value, KernelError> {
    let [nil, payload] = graph.poles[entry];
    let reader = Reader::new(graph, nil)?;
    Ok(json!({ "document": reader.read(payload, &mut work, 0)? }))
}
