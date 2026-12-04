import js from '@eslint/js';
import globals from 'globals';

const browserSources = ['src/{browser,runtime}.mjs', 'web/src/**/*.{mjs,jsx}'];

export default [
  { ignores: ['web/dist/**', 'web/public/**'] },
  js.configs.recommended,
  {
    files: ['**/*.mjs', '**/*.jsx'],
    rules: { 'max-lines': ['error', 1000] },
  },
  {
    files: ['**/*.mjs'],
    ignores: browserSources,
    languageOptions: { globals: globals.nodeBuiltin },
  },
  {
    files: [...browserSources, 'web/tests/e2e/**/*.mjs'],
    languageOptions: { globals: globals.browser },
  },
  {
    files: ['web/src/**/*.jsx'],
    languageOptions: { parserOptions: { ecmaFeatures: { jsx: true } } },
  },
];
