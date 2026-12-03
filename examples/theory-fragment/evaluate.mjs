// A finite interpreter for the decoded fragment. Every symbol interpretation
// comes from the chosen model; theorem and theory labels have no semantics here.
import { inspect } from './protocol.mjs';

export function interpretation(theory, model) {
  const domains = new Map(model.domains.map(({ id, values }) => [id, values]));
  const rows = new Map(model.tables.map(({ id, rows }) => [id, rows]));
  const functions = new Map([...rows].map(([id, table]) =>
    [id, new Map(table.map((row) => [row.slice(0, -1).join(','), row.at(-1)]))]));
  const cell = (symbol, args) => functions.get(symbol).get(args.join(','));
  function evaluate(ast) {
    let remaining = 100_000;
    function run([kind, ...fields], env) {
      if (--remaining < 0) throw new Error('Finite evaluation work limit exceeded');
      const [a, b] = fields;
      const read = (child) => run(child, env);
      switch (kind) {
        case 'var': return env.at(-1 - a);
        case 'nat': return b;
        case 'use': return run(theory.shared.get(a).ast, []);
        case 'call': {
          const args = b.map(read);
          const result = cell(a, args);
          if (result === undefined) throw new Error(`Operation ${a} is undefined on [${args}]`);
          return result;
        }
        case 'eq': return read(a) === read(b);
        case 'neq': return read(a) !== read(b);
        case 'lt': return read(a) < read(b);
        case 'not': return !read(a);
        case 'and': return fields.every(read);
        case 'or': return fields.some(read);
        case 'implies': return !read(a) || read(b);
        case 'iff': return read(a) === read(b);
        case 'forall': {
          function quantify(bound) {
            if (--remaining < 0) throw new Error('Finite quantification work limit exceeded');
            if (bound.length === a.length) return run(b, [...env, ...bound]);
            return domains.get(a[bound.length]).every((item) => quantify([...bound, item]));
          }
          return quantify([]);
        }
        default: throw new Error(`Unknown canonical AST node ${kind}`);
      }
    }
    return run(ast, []);
  }
  return { evaluate, cell, rows };
}

export function checkModels(fragment) {
  return [...fragment.theories.values()].flatMap((theory) =>
    [...theory.models.values()].map((model) => {
      const runtime = interpretation(theory, model);
      return {
        scope: [theory.id, theory.context, model.id],
        laws: model.checks.map((id) => {
          const { ast, status, source } = theory.laws.get(id);
          return { id, status, source, holds: runtime.evaluate(ast) };
        }),
        outsideWitness: [...theory.laws.keys()].filter((id) => !model.checks.includes(id)),
        expressions: [...theory.shared].map(([id, { ast }]) => ({ id, value: runtime.evaluate(ast) })),
      };
    }),
  );
}

export function checkMappings(fragment) {
  const runtime = ([id, context, modelId]) => {
    const theory = inspect(fragment, id, context);
    return interpretation(theory, theory.models.get(modelId));
  };
  return fragment.mappings.map(({ id, from, to, values, symbols, claims }) => {
    const left = runtime(from);
    const right = runtime(to);
    const image = new Map(values[2]);
    const symbolMap = new Map(symbols);
    const firstCollision = () => {
      const preimage = new Map();
      for (const [source, target] of image) {
        if (preimage.has(target)) return { distinctInputs: [preimage.get(target), source], commonImage: target };
        preimage.set(target, source);
      }
      return null;
    };

    function check(claim) {
      const { property, symbol, status } = claim;
      if (status !== 'finite-check') return { ...claim };
      let tested;
      let counterexample;
      if (property === 'function' || property === 'predicate') {
        const operation = property === 'function';
        const rows = left.rows.get(symbol).filter((row) => row.slice(0, -1).every((item) => image.has(item)));
        if (!rows.length) throw new Error(`No source rows in scope for mapping ${id} claim ${claim.id}`);
        tested = rows.length;
        counterexample = null;
        for (const row of rows) {
          const args = row.slice(0, -1);
          const sourceValue = row.at(-1);
          const mappedArgs = args.map((item) => image.get(item));
          const expected = operation ? image.get(sourceValue) : sourceValue;
          const actual = right.cell(symbolMap.get(symbol), mappedArgs);
          if (expected === undefined || actual !== expected) {
            counterexample = { args, mappedArgs, sourceValue, mappedValue: expected ?? null, targetValue: actual ?? null };
            break;
          }
        }
      } else {
        tested = image.size;
        counterexample = firstCollision();
      }
      return { ...claim, tested, verified: counterexample === null, counterexample };
    }
    return { id, from, to, values, symbols, claims: claims.map(check) };
  });
}
