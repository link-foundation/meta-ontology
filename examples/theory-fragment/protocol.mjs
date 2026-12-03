// The reader for theory-fragment/1. This module has no dependency on the example
// theories. The underlying document codec supplies the transport, not the grammar.
const operations = new Set(['function', 'predicate', 'disequality', 'equality-reflection', 'injective']);
const statuses = new Set(['assumption', 'axiom', 'definition', 'external-theorem', 'consequence', 'observation']);
const claimStatuses = new Set(['finite-check', 'asserted', 'external-certificate', 'open']);
const expressionRoles = new Set(['var', 'nat', 'use', 'call', 'eq', 'neq', 'lt',
  'not', 'and', 'or', 'implies', 'iff', 'forall']);

function require(condition, message) {
  if (!condition) throw new Error(`Invalid theory fragment: ${message}`);
}

function id(value) {
  require(Number.isSafeInteger(value) && value >= 0, 'expected a nonnegative declaration ID');
  return value;
}

function index(records, role) {
  require(Array.isArray(records), `missing ${role} declarations`);
  const result = new Map();
  for (const record of records) {
    const key = id(record.id);
    require(!result.has(key), `duplicate ${role} ${key}`);
    result.set(key, record);
  }
  return new Map([...result].sort(([a], [b]) => a - b));
}

function lookup(table, key, role) {
  require(table.has(key), `unresolved ${role} ${key}`);
  return table.get(key);
}

function ids(items, table, role) {
  require(Array.isArray(items) && new Set(items).size === items.length, `invalid ${role} list`);
  for (const key of items) lookup(table, key, role);
  return [...items].sort((a, b) => a - b);
}

const BOOL = 'Bool';

function readExpression(raw, scope, binders = [], budget = { left: 4096 }, depth = 0) {
  require(--budget.left >= 0 && depth < 48 && Array.isArray(raw), 'invalid expression or expression limit');
  const [kind, ...fields] = raw;
  const read = (child, variables = binders) => readExpression(child, scope, variables, budget, depth + 1);
  const formula = (child) => {
    const node = read(child);
    require(node.sort === BOOL, 'expected formula');
    return node.ast;
  };
  const arity = (n) => require(fields.length === n, `invalid ${kind} arity`);
  switch (kind) {
    case 'var': {
      arity(1);
      const position = binders.findLastIndex(({ id: key }) => key === fields[0]);
      require(position >= 0, `unbound variable ${fields[0]}`);
      return { sort: binders[position].sort, ast: ['var', binders.length - position - 1] };
    }
    case 'nat': {
      arity(2);
      const [sort, value] = fields;
      require(lookup(scope.sorts, sort, 'natural sort').kind === 'natural', 'expected a natural sort');
      return { sort, ast: ['nat', sort, id(value)] };
    }
    case 'use': {
      arity(1);
      const term = lookup(scope.shared, fields[0], 'admitted shared expression');
      return { sort: term.sort, ast: ['use', fields[0]] };
    }
    case 'call': {
      arity(2);
      const [symbolId, args] = fields;
      const symbol = lookup(scope.symbols, symbolId, 'admitted symbol');
      require(Array.isArray(args) && args.length === symbol.args.length, 'invalid application arity');
      const nodes = args.map((arg) => read(arg));
      require(nodes.every(({ sort }, i) => sort === symbol.args[i]), 'application sort mismatch');
      return { sort: symbol.result, ast: ['call', symbolId, nodes.map(({ ast }) => ast)] };
    }
    case 'eq':
    case 'neq':
    case 'lt': {
      arity(2);
      const [left, right] = fields.map((child) => read(child));
      require(left.sort !== BOOL && left.sort === right.sort, 'equality sort mismatch');
      if (kind === 'lt') require(scope.sorts.get(left.sort).kind === 'natural', 'expected a natural sort');
      return { sort: BOOL, ast: [kind, left.ast, right.ast] };
    }
    case 'not':
      arity(1);
      return { sort: BOOL, ast: [kind, formula(fields[0])] };
    case 'and':
    case 'or':
      require(fields.length >= 2, `invalid ${kind} arity`);
      return { sort: BOOL, ast: [kind, ...fields.map(formula)] };
    case 'implies':
    case 'iff':
      arity(2);
      return { sort: BOOL, ast: [kind, ...fields.map(formula)] };
    case 'forall': {
      arity(2);
      const [locals, body] = fields;
      require(Array.isArray(locals) && locals.length > 0, 'missing quantified binders');
      const localIds = new Set(binders.map(({ id: key }) => key));
      for (const local of locals) {
        require(!localIds.has(id(local.id)), 'duplicate active binder');
        localIds.add(local.id);
        lookup(scope.sorts, local.sort, 'binder sort');
      }
      require(localIds.size <= 16, 'active binder limit');
      const node = read(body, [...binders, ...locals]);
      require(node.sort === BOOL, 'expected quantified formula');
      return { sort: BOOL, ast: [kind, locals.map(({ sort }) => sort), node.ast] };
    }
    default:
      throw new Error(`Invalid theory fragment: unknown expression kind ${kind}`);
  }
}

function readModel(model, symbols, sorts, laws) {
  const { id: modelId, source } = model;
  const domains = index(model.domains, 'domain');
  require(domains.size === sorts.size, 'model needs every sort domain');
  const values = (sort) => lookup(domains, sort, 'domain').values;
  for (const [sortId, domain] of domains) {
    lookup(sorts, sortId, 'domain sort');
    require(Array.isArray(domain.values) && domain.values.length > 0, 'empty model domain');
    domain.values = [...index(domain.values.map((value) => ({ id: value })), 'value').keys()];
  }
  const tables = index(model.tables, 'table');
  require(tables.size === symbols.size, 'model needs every admitted symbol table');
  const value = (sort, item) => sort === BOOL ? typeof item === 'boolean' : values(sort).includes(item);
  for (const [symbolId, table] of tables) {
    const symbol = lookup(symbols, symbolId, 'table symbol');
    const { args, result, when } = symbol;
    const rows = new Set();
    require(Array.isArray(table.rows), 'missing table rows');
    for (const row of table.rows) {
      require(Array.isArray(row) && row.length === args.length + 1, 'table arity mismatch');
      const inputs = row.slice(0, -1);
      require(inputs.every((item, i) => value(args[i], item)) && value(result, row.at(-1)), 'table sort mismatch');
      const key = inputs.join(',');
      require(!rows.has(key), 'duplicate table arguments');
      rows.add(key);
    }
    if (when === undefined) {
      const expected = args.reduce((count, sort) => count * values(sort).length, 1);
      require(rows.size === expected, 'incomplete total table');
    } else {
      const admitted = lookup(tables, when, 'admission table').rows
        .filter((row) => row.at(-1) === true)
        .map((row) => row.slice(0, -1).join(','));
      require(rows.size === admitted.length && admitted.every((key) => rows.has(key)), 'form table disagrees with admission');
    }
    table.rows.sort((a, b) => {
      for (let i = 0; i < args.length; i++) {
        if (a[i] !== b[i]) return a[i] - b[i];
      }
      return 0;
    });
  }
  const occurrences = index(model.occurrences, 'occurrence');
  for (const { sort, value: denotation, poles } of occurrences.values()) {
    require(sort !== BOOL && value(sort, denotation), 'invalid occurrence denotation');
    require(Array.isArray(poles) && poles.length === 2, 'expected two ordered occurrence poles');
    for (const pole of poles) lookup(occurrences, pole, 'occurrence pole');
  }
  return { id: modelId, source, domains: [...domains.values()], tables: [...tables.values()],
    occurrences: [...occurrences.values()].map(({ id, sort, value, poles }) => ({ id, sort, value, poles })),
    checks: ids(model.checks, laws, 'model law') };
}

function readMappings(raw, theories, sources) {
  return [...index(raw, 'mapping').values()].map(({ id: key, source, from, to, values, symbols, claims }) => {
    lookup(sources, source, 'mapping provenance');
    const endpoint = (ref) => {
      require(Array.isArray(ref) && ref.length === 3, 'expected theory, context and model mapping endpoint');
      const [theoryId, context, modelId] = ref;
      const theory = lookup(theories, theoryId, 'mapping theory');
      require(theory.context === context, 'foreign mapping context');
      return [theory, lookup(theory.models, modelId, 'mapping model')];
    };
    const [left, leftModel] = endpoint(from);
    const [right, rightModel] = endpoint(to);
    const [a, b, pairs] = values;
    const domain = (model, sort) => {
      const found = model.domains.find(({ id: key }) => key === sort);
      require(found, 'unresolved mapping sort');
      return found.values;
    };
    const leftValues = domain(leftModel, a);
    const rightValues = domain(rightModel, b);
    require(pairs.length > 0 && new Set(pairs.map(([x]) => x)).size === pairs.length, 'mapping is not a function');
    require(pairs.every(([x, y]) => leftValues.includes(x) && rightValues.includes(y)), 'mapping value outside declared sorts');
    require(new Set(symbols.map(([x]) => x)).size === symbols.length, 'duplicate mapped symbol');
    for (const [x, y] of symbols) {
      const s = lookup(left.symbols, x, 'source mapping symbol');
      const t = lookup(right.symbols, y, 'target mapping symbol');
      require(s.args.every((sort) => sort === a) && t.args.every((sort) => sort === b) &&
        s.args.length === t.args.length && (s.result === BOOL ? t.result === BOOL : s.result === a && t.result === b),
      'incompatible mapped symbols');
    }
    return { id: key, source, from, to, values: [a, b, pairs.sort(([x], [y]) => x - y)], symbols: symbols.sort(([x], [y]) => x - y),
      claims: [...index(claims, 'mapping claim').values()].map(({ id: claim, property, symbol, status, holds }) => {
        require(operations.has(property) && claimStatuses.has(status) && (status === 'open' ? holds === null : typeof holds === 'boolean'),
          'invalid mapping claim');
        if (['function', 'predicate'].includes(property)) {
          require(symbols.some(([x]) => x === symbol), 'claim uses an unmapped symbol');
          require((lookup(left.symbols, symbol, 'claim symbol').result === BOOL) === (property === 'predicate'),
            'claim property and mapped symbol disagree');
        } else {
          require(symbol === undefined, 'relation claim takes no symbol');
        }
        return { id: claim, property, ...(symbol === undefined ? {} : { symbol }), status, holds };
      }) };
  });
}

// Read one decoded carrier, validating explicit admissions and reconstructing
// a canonical AST. Declaration IDs are internal references. Labels are metadata.
export function readFragment(document) {
  require(document?.protocol === 'theory-fragment/1', 'unsupported protocol');
  const data = structuredClone(document);
  const sources = index(data.sources, 'source');
  const sorts = index(data.sorts, 'sort');
  const symbols = index(data.symbols, 'symbol');
  const expressions = index(data.expressions, 'shared expression');
  for (const { kind } of sorts.values()) require(['abstract', 'natural'].includes(kind), 'unknown sort kind');
  for (const { args, result, when } of symbols.values()) {
    require(Array.isArray(args), 'missing ordered argument sorts');
    for (const sort of args) lookup(sorts, sort, 'argument sort');
    if (result !== BOOL) lookup(sorts, result, 'result sort');
    if (when !== undefined) {
      const guard = lookup(symbols, when, 'operation admission');
      require(guard.result === BOOL && guard.when === undefined && args.length === guard.args.length &&
        args.every((sort, i) => sort === guard.args[i]), 'invalid operation admission signature');
    }
  }
  const rawTheories = index(data.theories, 'theory');
  for (const expr of expressions.values()) ids(expr.theories, rawTheories, 'shared expression theory');
  const theories = new Map();
  for (const theory of rawTheories.values()) {
    const { id: key, context, version, frame, source } = theory;
    require(typeof version === 'string' && version.length > 0, 'missing theory version');
    id(context);
    const localSorts = new Map(ids(theory.sorts, sorts, 'admitted sort').map((sort) => {
      const { id, kind } = sorts.get(sort);
      return [sort, { id, kind }];
    }));
    const localSymbols = new Map(ids(theory.symbols, symbols, 'admitted symbol').map((sid) => {
      const { id, args, result, when } = symbols.get(sid);
      for (const sort of [...args, ...(result === BOOL ? [] : [result])]) lookup(localSorts, sort, 'admitted signature sort');
      if (when !== undefined) require(theory.symbols.includes(when), 'foreign operation admission');
      return [sid, { id, args, result, ...(when === undefined ? {} : { when }) }];
    }));
    require(Array.isArray(frame) && [0, 2].includes(frame.length), 'expected empty frame or two ordered pole symbols');
    ids(frame, localSymbols, 'frame pole');
    if (frame.length) {
      const [first, second] = frame.map((sid) => localSymbols.get(sid));
      require(first.args.length === 1 && first.args[0] === first.result &&
        second.args.length === 1 && second.args[0] === first.result && second.result === first.result &&
        first.when === undefined && second.when === undefined, 'invalid projection signature');
    }
    const grammar = Object.entries(theory.grammar ?? {}).sort();
    for (const [tag, marker] of grammar) {
      require(expressionRoles.has(tag), 'unknown grammar role');
      const { args, result } = lookup(localSymbols, marker, 'admitted grammar marker');
      require(args.length === 0 && result !== BOOL, 'grammar marker needs a constant declaration');
    }
    const scope = { sorts: localSorts, symbols: localSymbols, shared: new Map() };
    const shared = new Map();
    for (const expr of expressions.values()) {
      if (expr.theories.includes(key)) shared.set(expr.id, readExpression(expr.ast, scope));
    }
    const rawLaws = index(theory.laws, 'law');
    const laws = new Map();
    for (const law of rawLaws.values()) {
      require(law.context === context, 'foreign law context');
      require(statuses.has(law.status), 'unknown assertion status');
      const depends = ids(law.depends, rawLaws, 'local law dependency');
      require(!depends.includes(law.id), 'self-dependent law');
      const node = readExpression(law.ast, { ...scope, shared });
      require(node.sort === BOOL, 'law requires a formula');
      laws.set(law.id, { id: law.id, context, status: law.status, source: law.source, depends, ast: node.ast });
    }
    const models = new Map([...index(theory.models, 'model')].map(([mid, model]) => {
      require(model.context === context, 'foreign model context');
      return [mid, readModel(model, localSymbols, localSorts, laws)];
    }));
    theories.set(key, { id: key, version, context, frame, source, grammar,
      sorts: localSorts, symbols: localSymbols, shared, laws, models });
  }
  const mappings = readMappings(data.mappings, theories, sources);
  const provenance = [];
  function record(path, rows) {
    for (const row of rows) {
      lookup(sources, row.source, 'record provenance');
      provenance.push([path, row.id, row.source, row.label ?? null]);
    }
  }
  record('sort', sorts.values());
  record('symbol', symbols.values());
  record('expression', expressions.values());
  record('theory', data.theories);
  record('mapping', data.mappings);
  for (const theory of data.theories) {
    record(`${theory.id}/law`, theory.laws);
    record(`${theory.id}/model`, theory.models);
    for (const model of theory.models) record(`${theory.id}/${model.id}/occurrence`, model.occurrences);
  }
  provenance.sort(([a, x], [b, y]) => a === b ? x - y : a < b ? -1 : 1);
  return { protocol: data.protocol, sources, provenance, theories, mappings };
}

export function inspect(fragment, theoryId, context) {
  const theory = lookup(fragment.theories, theoryId, 'theory');
  require(theory.context === context, 'foreign inspection context');
  return theory;
}
