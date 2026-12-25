// Run by "npm version": copy the new version from package.json to the Tauri files
import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';

const version = process.env.npm_package_version;
if (!version) throw new Error('Run this through "npm version"');

function replace(file, pattern) {
  const text = readFileSync(file, 'utf8');
  if (!pattern.test(text)) throw new Error(`No version found in ${file}`);
  writeFileSync(file, text.replace(pattern, `$1${version}$2`));
}

replace('src-tauri/Cargo.toml', /(\[package\][^[]*?\nversion = ")[^"]*(")/);
replace('src-tauri/Cargo.lock', /(name = "maxodx-curator"\r?\nversion = ")[^"]*(")/);
replace('src-tauri/tauri.conf.json', /("version": ")[^"]*(")/);
execFileSync('git', ['add', 'src-tauri/Cargo.toml', 'src-tauri/Cargo.lock', 'src-tauri/tauri.conf.json']);
