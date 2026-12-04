import { defineConfig } from 'eslint/config';

export default defineConfig([
  {
    ignores: ['browser/dist/**', 'test-results/**'],
  },
  {
    files: ['**/*.mjs', '**/*.jsx'],
    languageOptions: { parserOptions: { ecmaFeatures: { jsx: true } } },
    rules: {
      'eqeqeq': ['error', 'always', { null: 'ignore' }],
      'max-lines': ['error', { max: 1000 }],
      'no-constant-binary-expression': 'error',
      'no-debugger': 'error',
      'no-duplicate-imports': 'error',
      'no-loss-of-precision': 'error',
      'no-unreachable': 'error',
      'no-unsafe-finally': 'error',
      'no-unused-expressions': ['error', { enforceForJSX: true, allowShortCircuit: true }],
      'prefer-const': 'error',
    },
  },
]);
