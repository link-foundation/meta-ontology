import { defineConfig } from 'eslint/config';
import js from '@eslint/js';
import globals from 'globals';

export default defineConfig([
  {
    ignores: ['browser/dist/**', 'test-results/**', 'node_modules/**'],
  },
  js.configs.recommended,
  {
    files: ['**/*.mjs', '**/*.jsx'],
    languageOptions: { globals: { ...globals.nodeBuiltin, ...globals.browser } },
  },
  {
    files: ['**/*.jsx'],
    plugins: {
      jsx: {
        rules: {
          'uses-vars': {
            create(context) {
              return {
                JSXOpeningElement(node) {
                  let name = node.name;
                  while (name.type === 'JSXMemberExpression') name = name.object;
                  if (name.type === 'JSXIdentifier' && /^[A-Z]/.test(name.name))
                    context.sourceCode.markVariableAsUsed(name.name, node);
                },
              };
            },
          },
        },
      },
    },
    rules: { 'jsx/uses-vars': 'error' },
  },
  {
    files: ['**/*.mjs', '**/*.jsx'],
    languageOptions: { parserOptions: { ecmaFeatures: { jsx: true } } },
    rules: {
      eqeqeq: ['error', 'always', { null: 'ignore' }],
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
