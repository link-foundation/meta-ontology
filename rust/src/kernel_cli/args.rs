//! The command line of `meta-ontology kernel`: its subcommands and the
//! options several of them share.

use std::path::PathBuf;

use clap::{Args, Subcommand};

/// The foundation a command reads and evaluates its networks under.
///
/// A foundation is the vocabulary the kernel recognises (`rule`, `not`,
/// `and`, `or`, ...), its resource bounds and the words its verdicts are
/// reported in. The default is `core`; another one is declared as links in
/// a `.lino` file and selected by name.
#[derive(Args, Debug, Clone, Default)]
pub struct FoundationArgs {
    /// Name of the foundation to use (default `core`).
    #[arg(long, value_name = "NAME")]
    pub foundation: Option<String>,
    /// `.lino` files or directories declaring foundations.
    #[arg(long = "foundations", value_name = "PATH", num_args = 1..)]
    pub foundations: Vec<String>,
}

/// How the resources of foreign ontologies are named.
///
/// The name of an IRI depends on the IRI alone: a well-known namespace has
/// one short name (`rdfs.`, `owl.`, `schema.`, `wd.`...), any other IRI
/// keeps its full text. So one resource has one name in every file, however
/// each file abbreviates it, and files merge on what they share. The table
/// of well-known namespaces is `networks/prefixes/well-known.lino`.
#[derive(Args, Debug, Clone, Default)]
pub struct NamingArgs {
    /// A `prefix=IRI` pair naming a namespace; it wins over the table of
    /// prefixes. May be repeated.
    #[arg(long = "prefix", value_name = "PREFIX=IRI")]
    pub prefixes: Vec<String>,
    /// A `.lino` table of prefixes to use instead of the built-in one
    /// (`p` described by `namespace <IRI>`, as in
    /// `networks/prefixes/well-known.lino`). May be repeated: the tables
    /// are read one after the other.
    #[arg(long = "prefix-table", value_name = "PATH")]
    pub prefix_tables: Vec<PathBuf>,
    /// Also use the prefixes each file declares for itself (`@prefix`,
    /// `xmlns:`, `@context`). Two files that give one prefix to two
    /// namespaces are then refused.
    #[arg(long = "declared-prefixes")]
    pub declared_prefixes: bool,
}

/// Networks are given as files, directories, or `name=path` pairs.
///
/// A file becomes one context named after its stem, a directory becomes one
/// context per file named after the relative path with dots
/// (`theories/zfc.lino` is `theories.zfc`), and `name=path` overrides the
/// context name of a file.
///
/// A file that is not Links Notation is imported first, its format told
/// from its extension: `.nt`, `.nq`, `.ttl`, `.rdf`/`.owl`/`.xml`,
/// `.jsonld`, `.kif`, `.json` (Wikidata entities or JSON-LD),
/// `.csv`/`.tsv` (`ConceptNet` assertions) and `.txt` (plain text, one
/// segment to parse per line). `sumo=dir` reads every file of
/// a directory into the one namespace `sumo`.
#[derive(Args, Debug, Clone, Default)]
pub struct NetworkArgs {
    /// `.lino` files, directories or `name=path` pairs to load.
    #[arg(long = "network", short = 'n', value_name = "PATH", num_args = 1..)]
    pub networks: Vec<String>,
    /// Print the JSON API response instead of a human rendering.
    #[arg(long)]
    pub json: bool,
    #[command(flatten)]
    pub foundation: FoundationArgs,
    #[command(flatten)]
    pub naming: NamingArgs,
}

/// Resource bounds for rule saturation (default 10000 facts, 64 rounds,
/// depth 16).
#[derive(Args, Debug, Clone, Copy, Default)]
pub struct BoundsArgs {
    /// Maximum number of derived facts.
    #[arg(long = "max-facts")]
    pub facts: Option<u64>,
    /// Maximum number of rounds.
    #[arg(long = "max-rounds")]
    pub rounds: Option<u64>,
    /// Maximum nesting depth of a derived term.
    #[arg(long = "max-depth")]
    pub depth: Option<u64>,
}

#[derive(Subcommand, Debug)]
pub enum KernelCmd {
    /// Print kernel and API version.
    Version,
    /// Read a foreign ontology into Links Notation.
    ///
    /// One statement becomes one link that describes its subject: an RDF
    /// triple `s p o` is `p o` indented under `s`, the link `(s (p o))`, and
    /// KIF `(subclass Human Hominid)` is `sumo.subclass sumo.Hominid` under
    /// `sumo.Human`. The links go to stdout; what was read and what was
    /// left out goes to stderr. Every other command takes foreign files
    /// directly (`kernel merge schema.ttl sumo=Merge.kif`); this one is for
    /// keeping the result and for the options.
    Import {
        /// File to read, or `-` for stdin (then give `--format`).
        file: String,
        /// Format, when the file name does not tell: ntriples, nquads,
        /// turtle, rdfxml, jsonld, kif, wikidata, conceptnet, framenet or
        /// text.
        #[arg(long, value_name = "FORMAT")]
        format: Option<String>,
        /// Name of the import: the context of its links and the scope of
        /// its blank nodes (default: the file's stem).
        #[arg(long, value_name = "NAME")]
        context: Option<String>,
        /// Prefix of names that have no namespace of their own, such as
        /// KIF symbols (default: the context).
        #[arg(long, value_name = "PREFIX")]
        namespace: Option<String>,
        /// Base IRI that relative IRIs are resolved against.
        #[arg(long, value_name = "IRI")]
        base: Option<String>,
        #[command(flatten)]
        naming: NamingArgs,
        /// Keep labels in this language only (Wikidata); may be repeated.
        #[arg(long = "language", value_name = "TAG")]
        languages: Vec<String>,
        /// Also read Horn implications as kernel rules (KIF).
        #[arg(long)]
        rules: bool,
        /// Keep the case of words as written (text); by default a word is
        /// read in lower case and its written form kept as its `surface`.
        #[arg(long = "keep-case")]
        keep_case: bool,
        /// Print the JSON API response instead of the links.
        #[arg(long)]
        json: bool,
        #[command(flatten)]
        foundation: FoundationArgs,
    },
    /// List the foreign formats `import` reads, one per line, and on standard
    /// error those `export` writes.
    Formats,
    /// Parse each nonblank line using the supplied chart parser and grammar.
    Parse {
        /// UTF-8 input file or `-` for stdin.
        file: String,
        /// Prefix for the input segments and positions (default `text`).
        #[arg(long)]
        context: Option<String>,
        /// Keep token case when consulting the grammar.
        #[arg(long)]
        keep_case: bool,
        #[command(flatten)]
        net: NetworkArgs,
    },
    /// Emit the tokens of one concrete parse tree with canonical spaces.
    Emit {
        /// A ground Links Notation tree from `parse`.
        tree: String,
        /// Print tokens as well as text in the JSON API response.
        #[arg(long)]
        json: bool,
    },
    /// Write a network as RDF: ntriples, nquads, turtle or jsonld.
    ///
    /// Each description `(s (p o))` is the triple `s p o`, with the IRIs an
    /// import gives the names; every other link (a definition, a rule) is
    /// written whole, as Links Notation in a literal, so importing the
    /// export gives the links back. The networks may be foreign:
    /// `kernel export --format turtle -n schema.jsonld` converts. The
    /// document goes to stdout; what was written goes to stderr.
    Export {
        /// ntriples, nquads, turtle or jsonld.
        #[arg(long, value_name = "FORMAT")]
        format: String,
        /// Context written as the default graph (default: that of the
        /// first link). The others are named graphs in nquads and jsonld.
        #[arg(long, value_name = "NAME")]
        context: Option<String>,
        #[command(flatten)]
        net: NetworkArgs,
    },
    /// Merge networks deterministically with a policy, keeping provenance.
    ///
    /// Foreign ontologies are imported first, so
    /// `kernel merge schema.ttl sumo=Merge.kif wd=Q42.json` unifies them
    /// into one network that remembers which link came from where.
    Merge {
        /// Input networks (files, directories or `name=path`), in order.
        inputs: Vec<String>,
        /// Policy network: the word `exclusive` with `a b` indented under it,
        /// the word `functional` with `p` indented under it.
        #[arg(long, value_name = "PATH")]
        policy: Option<PathBuf>,
        /// Print the JSON API response instead of the merged `.lino`.
        #[arg(long, conflicts_with = "spill")]
        json: bool,
        /// Hold the merge in this directory instead of in memory: one input
        /// is read at a time, and the merged links are written out bucket
        /// by bucket. The links are those of the merge in memory, in
        /// another order. The work files go to a directory of their own
        /// inside DIR, removed at the end, so DIR is left as it was.
        #[arg(long, value_name = "DIR")]
        spill: Option<PathBuf>,
        /// Number of buckets of `--spill`: more buckets, less memory for
        /// each (default 256). Everything about one name is in one bucket.
        #[arg(long, value_name = "N", requires = "spill")]
        buckets: Option<usize>,
        #[command(flatten)]
        foundation: FoundationArgs,
        #[command(flatten)]
        naming: NamingArgs,
    },
    /// Check that no name is defined twice among sibling statements.
    ///
    /// A name is defined once, by the link it cannot exist without; what
    /// else is known of it is a description, indented under the definition.
    /// Repeating `name:` on a following line reads as a mistake. Exit code 2
    /// when a file defines a name twice.
    Lint {
        /// `.lino` files or directories to check.
        paths: Vec<String>,
        /// Print the JSON API response instead of one line per finding.
        #[arg(long)]
        json: bool,
    },
    /// Report the active foundation: every role, its word and who defined it.
    ///
    /// The report is byte-identical across the Rust and JS runtimes.
    Foundation {
        /// Networks that may declare foundations of their own.
        #[arg(long = "network", short = 'n', value_name = "PATH", num_args = 1..)]
        networks: Vec<String>,
        /// Print the foundation as a `.lino` declaration instead.
        #[arg(long)]
        lino: bool,
        /// Print the JSON API response instead of the report.
        #[arg(long)]
        json: bool,
        #[command(flatten)]
        foundation: FoundationArgs,
    },
    /// Prove a goal from the network's axioms and rules.
    ///
    /// Exit code 2 when the verdict is not `proven` (refuted or unknown).
    Prove {
        /// Goal link: a definition `a: c a`, a description `a (p o)` or a
        /// relation `(in x y)`.
        goal: String,
        #[command(flatten)]
        net: NetworkArgs,
        #[command(flatten)]
        bounds: BoundsArgs,
    },
    /// Prove a statement about every matching link of the network.
    ///
    /// The statement has the shape of a rule, `(premises) (conclusions)`:
    /// whenever the premises match, the conclusions hold. Variables that
    /// occur only in the conclusions are existential, so
    /// `($x: $t $x) ($t: $u $t)` reads "every type in use is defined".
    /// Exit code 2 when the verdict is not `proven`; the trace then lists
    /// the counterexamples.
    Entails {
        /// Statement, e.g. `($x: $t $x) ($t: $u $t)`.
        #[arg(required_unless_present = "marked")]
        statement: Option<String>,
        /// Check every statement stored as data under this marker word
        /// (`t: theorem premises conclusions`).
        #[arg(long, value_name = "WORD", conflicts_with = "statement")]
        marked: Option<String>,
        /// Ask about the links as written: apply no rule.
        #[arg(long)]
        stated: bool,
        /// List up to this many instances in the trace (default 8).
        #[arg(long, value_name = "N")]
        listed: Option<u64>,
        #[command(flatten)]
        net: NetworkArgs,
        #[command(flatten)]
        bounds: BoundsArgs,
    },
    /// Four-valued (Belnap) value of a goal, optionally within contexts.
    Value {
        /// Goal duplet.
        goal: String,
        /// Restrict evaluation to these contexts.
        #[arg(long = "context", short = 'c', value_name = "NAME")]
        contexts: Vec<String>,
        #[command(flatten)]
        net: NetworkArgs,
        #[command(flatten)]
        bounds: BoundsArgs,
    },
    /// Coinductive equivalence proof between two terms.
    ///
    /// Exit code 2 when the verdict is not `proven`.
    Equivalent {
        /// First term.
        a: String,
        /// Second term.
        b: String,
        /// `structural` (bisimulation) or `named` (names matter).
        #[arg(long, default_value = "structural")]
        mode: String,
        #[command(flatten)]
        net: NetworkArgs,
    },
    /// Content-addressed canonical hash of a network.
    Hash {
        /// `structural` or `named`.
        #[arg(long, default_value = "structural")]
        mode: String,
        /// Also print the canonical serialisation.
        #[arg(long)]
        canonical: bool,
        #[command(flatten)]
        net: NetworkArgs,
    },
    /// Canonical serialisation (insertion order and sorted) of a network.
    Normalize {
        #[command(flatten)]
        net: NetworkArgs,
    },
    /// Run the network's rules to a fixed point and print the result.
    Derive {
        #[command(flatten)]
        net: NetworkArgs,
        #[command(flatten)]
        bounds: BoundsArgs,
    },
    /// Rewrite a network into another language base with a lexicon.
    ///
    /// Exit code 2 when the rewriting is not lossless or the lexicon does
    /// not cover every name (`complete false`).
    Render {
        /// Lexicon base, e.g. `ru` or `es`.
        #[arg(long)]
        base: String,
        /// Lexicon networks; defaults to the network itself.
        #[arg(long = "lexicon", short = 'l', value_name = "PATH")]
        lexicons: Vec<String>,
        #[command(flatten)]
        net: NetworkArgs,
    },
    /// Run `.lino` conformance suites against a base network.
    ///
    /// Exit code 1 when any check fails.
    Conformance {
        /// Suite files or directories.
        suites: Vec<String>,
        #[command(flatten)]
        net: NetworkArgs,
    },
    /// Serve the JSON API: one request per stdin line, one response per line.
    Api,
}
