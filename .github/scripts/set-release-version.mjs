import { readFileSync, writeFileSync } from "node:fs";

const read = (file) => readFileSync(file, "utf8");
const pkg = JSON.parse(read("package.json"));
const [major, minor, patch] = pkg.version.split(".").map(Number);
const run = Number(process.env.GITHUB_RUN_NUMBER);
const nextPatch = patch + run;
if (
  !Number.isSafeInteger(run) ||
  run < 1 ||
  !Number.isSafeInteger(nextPatch) ||
  nextPatch > 65535
) {
  throw new Error("Release patch must fit the Windows installer version range");
}
const version = [major, minor, nextPatch].join(".");

for (const file of [
  "package.json",
  "package-lock.json",
  "src-tauri/tauri.conf.json",
]) {
  const data = JSON.parse(read(file));
  data.version = version;
  if (file === "package-lock.json") data.packages[""].version = version;
  writeFileSync(file, JSON.stringify(data, null, 2) + "\n");
}

for (const file of ["src-tauri/Cargo.toml", "src-tauri/Cargo.lock"]) {
  const content = read(file);
  const entry = `name = "${pkg.name}"\nversion = "${pkg.version}"`;
  const normalized = content.replaceAll("\r\n", "\n");
  if (normalized.split(entry).length !== 2)
    throw new Error(`Unexpected package entry in ${file}`);
  writeFileSync(
    file,
    normalized.replace(entry, `name = "${pkg.name}"\nversion = "${version}"`),
  );
}
console.log(`Release version: ${version}`);
