# 03 — CLI

Goal: a small CLI that consumes the library and gives reviewers a way to
inspect the ontology by hand.

Implementation: `rust/src/main.rs` and `rust/src/kernel_cli.rs`, parsed via
`lino_arguments`.

## Dictionary subcommands

```
meta-ontology list                  # print all concept names, alphabetically
meta-ontology show <name>           # print a concept's label, definitions, mappings
meta-ontology check-words <path>    # exit non-zero if any word is unknown
meta-ontology langs                 # languages that have exponents
meta-ontology validate              # validate all catalog contract layers
meta-ontology export-json           # the versioned public model as JSON
meta-ontology json-schema           # the generated interchange JSON Schema
meta-ontology plan-import <file>    # a side-effect-free import plan
meta-ontology search <query>        # ids, names, labels, aliases, definitions
```

`--data <dir>` (or `META_ONTOLOGY_DATA`) reads another dictionary folder.

### Examples

```text
$ meta-ontology list | head -5
a_long_time
a_short_time
above
after
all

$ meta-ontology show thing
name:     thing
label:    Thing
origin:   lino
definitions:
  - thing is something or someone
  - thing is the most general kind of concept
  - thing can be a body or not a body
mappings:
  - ~ schema.Thing
  - ~ owl.Thing
  - ~ wd.Q35120
  - ~ sumo.Entity

$ meta-ontology langs
en
es
ru

$ meta-ontology validate
valid: schema v1, 135 concepts, 24 relationships

$ meta-ontology check-words README.md
ok: every word in README.md is covered
```

When a word is unknown, `check-words` lists it with its file and line and
exits with 1:

```text
1 unknown words found:
  - "elucidate" in CONTRIBUTING.md:32
```

## Kernel subcommands

`meta-ontology kernel <command>` works on `.lino` networks and on published
ontology files; it does not read `data/` unless asked to.

| Command | Purpose |
|---|---|
| `version` | Kernel and API version |
| `import` | Read a foreign ontology into Links Notation |
| `formats` | List the foreign formats `import` reads |
| `merge` | Merge networks deterministically with a policy, keeping provenance |
| `lint` | Check that no name is defined twice (what describes a name is indented under its one definition) |
| `foundation` | Report the active foundation: every role, its word and who defined it |
| `prove` | Prove a goal from the network's axioms and rules |
| `entails` | Prove a statement about every matching link of the network |
| `value` | Four‑valued value of a goal, optionally within contexts |
| `equivalent` | Coinductive equivalence proof between two terms |
| `hash` | Content‑addressed canonical hash of a network |
| `normalize` | Canonical serialisation of a network |
| `derive` | Run the network's rules to a fixed point and print the result |
| `render` | Rewrite a network into another language base with a lexicon |
| `conformance` | Run `.lino` conformance suites against a base network |
| `api` | Serve the JSON API: one request per line of standard input |

```text
$ meta-ontology kernel lint networks data
44 files, 0 names defined twice

$ meta-ontology kernel entails --marked theorem \
    -n networks/kernel networks/semantics networks/foundations networks/theorems
proven (11 of 11 proven)
…
```

## Subcommands that are planned

| Cmd | Milestone | Purpose |
|-----|-----------|---------|
| `dot` | M1 | Emit Graphviz DOT |
| `graph --json` | M1 | Graph JSON for the web app |
| `mappings <name>` | M2 | List cross‑ontology mappings (`show` lists them today) |
| `serve` | M3 | Start the HTTP microservice |

## Argument parsing

`lino_arguments::Parser` (which re‑exports clap) with the
`#[derive(Subcommand)]` pattern:

```rust
#[derive(Parser)]
#[command(name = "meta-ontology", about = "Meta-ontology library + CLI")]
struct Cli {
    #[arg(long, env = "META_ONTOLOGY_DATA")]
    data: Option<PathBuf>,
    #[command(subcommand)]
    cmd: Cmd,
}
```

## Exit codes

- `0` — success
- `1` — known error (unknown words, missing concept, parse error, invalid
  catalog, a failed conformance case)
- `2` — usage error (clap default). The kernel commands also use it for "it
  ran, and the answer is no": `prove`, `entails` and `equivalent` when the
  verdict is not `proven`, `lint` when a name is defined twice, `render`
  when the rewriting is not lossless or not complete. With `--json` the
  answer is in the response and the exit code stays `0`.

## Where the integration tests are

`tests/integration/cli.rs` for the dictionary commands and
`tests/integration/kernel_cli.rs` for the kernel commands; both run the built
binary.
