import { createRequire } from 'node:module';
import { homedir } from 'node:os';
import { join } from 'node:path';

const tools = process.env.RICEMATH_JS_TOOLS ?? join(homedir(), '.local/share/ricemath-js-tools');
const req = createRequire(join(tools, 'package.json'));
const tseslint = req('typescript-eslint');
// Load typescript from the same prefix so the parser does not pick another copy.
req('typescript');

const configDir = import.meta.dirname;

export default tseslint.config(
  ...tseslint.configs.strictTypeChecked,
  ...tseslint.configs.stylisticTypeChecked,
  {
    basePath: configDir,
    files: ['src/**/*.ts', 'tests/**/*.ts'],
    languageOptions: {
      parserOptions: {
        projectService: {
          allowDefaultProject: ['tests/*.ts'],
          defaultProject: join(configDir, 'tsconfig.json'),
          maximumDefaultProjectFileMatchCount_THIS_WILL_SLOW_DOWN_LINTING: 16,
        },
        tsconfigRootDir: configDir,
      },
    },
    rules: {
      'no-warning-comments': 'error',
      '@typescript-eslint/explicit-function-return-type': 'error',
      'max-lines-per-function': ['error', 80],
      complexity: ['error', 20],
    },
  },
);
