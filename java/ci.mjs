// Workflow helpers use only Node's standard library. The replay command is offline; only publishing accesses the network.
import { appendFileSync, existsSync, mkdirSync, readFileSync, copyFileSync, mkdtempSync, readdirSync, rmdirSync } from 'node:fs';
import { join, resolve, delimiter } from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

function run(command, args, options = {}) {
  const result = spawnSync(command, args, { stdio: 'inherit', ...options });
  if (result.error || result.status !== 0) throw new Error(`${command} failed`);
  return result;
}
const version = readFileSync('Cargo.toml', 'utf8').match(/^version = "([^"]+)"/m)[1];
const artifact = `ricemath-fluid-compressible-${version}`;
const repository = `https://repo.maven.apache.org/maven2/com/ricemath/ricemath-fluid-compressible/${version}/${artifact}.pom`;

async function alreadyPublished() {
  const response = await fetch(repository, { method: 'HEAD' });
  if (response.ok) return true;
  if (response.status === 404) return false;
  throw new Error(`Maven Central version check failed: HTTP ${response.status}`);
}

export async function main(command) {
switch (command) {
  case 'jdk': {
    // Hosted runner images expose installed JDKs through JAVA_HOME_<version>_<arch>.
    const arch = process.arch === 'arm64' ? 'ARM64' : 'X64';
    const homes = Object.entries(process.env)
      .filter(([key]) => new RegExp(`^JAVA_HOME_(2[2-9]|[3-9][0-9])_${arch}$`).test(key))
      .sort(([a], [b]) => b.localeCompare(a));
    if (process.env.JAVA_HOME) homes.push(['JAVA_HOME', process.env.JAVA_HOME]);
    const selected = homes.find(([, home]) => {
      const result = spawnSync(join(home, 'bin', 'javac'), ['--version'], { encoding: 'utf8' });
      return result.status === 0 && Number(result.stdout.match(/javac (\d+)/)?.[1]) >= 22;
    });
    if (!selected) throw new Error('Runner needs an installed native JDK 22 or newer');
    appendFileSync(process.env.GITHUB_ENV, `JAVA_HOME=${selected[1]}\n`);
    appendFileSync(process.env.GITHUB_PATH, `${join(selected[1], 'bin')}\n`);
    break;
  }
  case 'replay': {
    mkdirSync('target/java/tests', { recursive: true });
    const sources = ['BindingTest', 'LoaderTest', 'PackagingTest', 'MeasuredTest'].map(name =>
      `java/src/test/java/com/ricemath/fluidcompressible/${name}.java`);
    const jar = resolve(`dist/${artifact}.jar`);
    run('javac', ['--release', '22', '-Xlint:all', '-Werror', '-cp', jar, '-d', 'target/java/tests', ...sources]);
    const env = { ...process.env };
    for (const key of ['RICEMATH_FLUID_COMPRESSIBLE_LIB', 'LD_LIBRARY_PATH', 'DYLD_LIBRARY_PATH',
      'JAVA_TOOL_OPTIONS', 'JDK_JAVA_OPTIONS', '_JAVA_OPTIONS']) delete env[key];
    const temporary = resolve(mkdtempSync('target/java/replay-native-'));
    run('java', ['-Djava.io.tmpdir=' + temporary, '--enable-native-access=ALL-UNNAMED', '-Djava.library.path=', '-cp',
      `${jar}${delimiter}target/java/tests`, 'com.ricemath.fluidcompressible.BindingTest'], { env, timeout: 60000 });
    if (readdirSync(temporary).length !== 0) throw new Error('Extracted native library survived JVM shutdown');
    rmdirSync(temporary);
    run('java', ['--enable-native-access=ALL-UNNAMED', '-Djava.library.path=', '-Dos.arch=unsupported-test',
      '-cp', `${jar}${delimiter}target/java/tests`, 'com.ricemath.fluidcompressible.LoaderTest', 'failure'],
    { env, timeout: 10000 });
    break;
  }
  case 'publish': {
    if (process.env.GITHUB_EVENT_NAME !== 'push' || process.env.GITHUB_REF !== `refs/tags/v${version}`) {
      throw new Error('Publishing requires a push of v plus the Cargo/POM version');
    }
    if (await alreadyPublished()) {
      console.log(`Maven Central already has ${artifact}; nothing to publish`);
      break;
    }
    const required = ['MAVEN_CENTRAL_USERNAME', 'MAVEN_CENTRAL_PASSWORD', 'GPG_PRIVATE_KEY', 'GPG_PASSPHRASE'];
    for (const key of required) if (!process.env[key]) throw new Error(`Publishing stopped: missing secret ${key}`);
    run('gpg', ['--batch', '--import'], { input: process.env.GPG_PRIVATE_KEY, stdio: ['pipe', 'ignore', 'ignore'] });
    const folder = `target/central/com/ricemath/ricemath-fluid-compressible/${version}`;
    mkdirSync(folder, { recursive: true });
    const files = [`${artifact}.jar`, `${artifact}-sources.jar`, `${artifact}-javadoc.jar`, `${artifact}.pom`];
    for (const file of files) {
      if (!existsSync(`dist/${file}`)) throw new Error(`Missing tested Maven artifact ${file}`);
      copyFileSync(`dist/${file}`, `${folder}/${file}`);
      run('gpg', ['--batch', '--yes', '--pinentry-mode', 'loopback', '--passphrase-fd', '0',
        '--armor', '--detach-sign', `${folder}/${file}`],
      { input: process.env.GPG_PASSPHRASE, stdio: ['pipe', 'inherit', 'inherit'] });
    }
    // The Central bundle has Maven repository paths, signatures and checksums.
    const { createHash } = await import('node:crypto');
    const { writeFileSync } = await import('node:fs');
    for (const file of readdirSync(folder)) {
      for (const algorithm of ['md5', 'sha1']) {
        writeFileSync(`${folder}/${file}.${algorithm}`, createHash(algorithm).update(readFileSync(`${folder}/${file}`)).digest('hex'));
      }
    }
    run('jar', ['--create', '--file', 'target/central-bundle.zip', '--no-manifest', '-C', 'target/central', '.']);
    const body = new FormData();
    body.append('bundle', new Blob([readFileSync('target/central-bundle.zip')]), 'central-bundle.zip');
    const token = Buffer.from(`${process.env.MAVEN_CENTRAL_USERNAME}:${process.env.MAVEN_CENTRAL_PASSWORD}`).toString('base64');
    const response = await fetch('https://central.sonatype.com/api/v1/publisher/upload?publishingType=AUTOMATIC', {
      method: 'POST', headers: { Authorization: `Bearer ${token}` }, body,
    });
    if (!response.ok) throw new Error(`Maven Central upload failed: HTTP ${response.status}`);
    console.log(`Maven Central accepted deployment ${await response.text()}`);
    break;
  }
  default: throw new Error('Expected jdk, replay or publish');
}

}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  await main(process.argv[2]);
}
