// Builds the anonymizer (crates/guess-elo-wasm) with wasm-pack into its pkg/ directory;
// arguments go to cargo. Panic and parse-error locations name source files, so the
// toolchain's and Cargo's directories are remapped to keep the build machine's paths out of
// the bundle (as in the replay packer).
import { execFileSync } from 'node:child_process'
import { homedir } from 'node:os'
import { join } from 'node:path'

const sysroot = execFileSync('rustc', ['--print', 'sysroot'], { encoding: 'utf8' }).trim()
const cargoHome = process.env.CARGO_HOME ?? join(homedir(), '.cargo')
const rustflags = [
  ...(process.env.RUSTFLAGS?.split(' ').filter(Boolean) ?? []),
  `--remap-path-prefix=${sysroot}=/rust`,
  `--remap-path-prefix=${cargoHome}=/cargo`
]
// The encoded form keeps paths with spaces in one flag.
const env = { ...process.env, CARGO_ENCODED_RUSTFLAGS: rustflags.join('\x1f') }

try {
  execFileSync(
    'wasm-pack',
    [
      'build',
      '../crates/guess-elo-wasm',
      '--target',
      'bundler',
      '--release',
      '--out-dir',
      'pkg',
      '--',
      ...process.argv.slice(2)
    ],
    { stdio: 'inherit', env }
  )
} catch (error) {
  process.exit(error.status ?? 1)
}
