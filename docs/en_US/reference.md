# Reference

## Table of contents

- [HTTP requests](#http)
- [Console](#console)
- [Running commands](#run-command)
- [Working with binary data](#binary-data)
- [Accessing S3](#s3)
- [Command-line arguments](#cli)
- [Working with local files](#file)
- [Process information](#process)
- [Script metadata](#import-meta)
- [Version numbers](#semver)

<h2 id="http">HTTP requests</h2>

The standard fetch API is supported.

```ts
let response = await fetch("https://example.com");
if (!response.ok) throw new Error(`HTTP ${response.status}`);
console.log(await response.text());
```

<h2 id="console">Console</h2>

The standard console API is supported.

```ts
console.log("Hello", { name: "Snek" });
console.time("work");
console.count("items");
console.timeEnd("work");
console.assert(1 + 1 === 2, "Unexpected result");
```

<h2 id="run-command">Running commands</h2>

Run a command, or use `.text()` to get its output:

```ts
import { $ } from "snek";

await $`echo "Hello World"`;

let name = "Snek";
let output = await $`echo ${name}`.text();
console.log(output); // "Snek\n"
```

If a command outputs JSON, parse it directly:

```ts
import { $ } from "snek";

let data = await $`echo '{"name":"Snek"}'`.json<{ name: string }>();
console.log(data.name); // "Snek"
```

Read the output line by line:

```ts
import { $ } from "snek";

for await (let line of $`printf 'first\nsecond\n'`.lines()) {
  console.log(line); // "first", then "second"
}
```

<h2 id="binary-data">Working with binary data</h2>

You can modify a `Buffer` byte by byte. A `Blob` keeps the data from when it was
created, even if the original buffer changes:

```ts
import { Buffer, Blob } from "snek";

let bytes = Buffer.from("Hello");
let blob = new Blob([bytes], { type: "text/plain" });

bytes[0] = 104;

console.log(await new Blob([bytes]).text()); // "hello"
console.log(await blob.text()); // "Hello"
console.log(blob.size); // 5
console.log(blob.type); // "text/plain"
console.log(await blob.slice(0, 2).text()); // "He"
```

<h2 id="s3">Accessing S3</h2>

Enter your credentials and bucket name to read and write objects:

```ts
import { S3Client } from "snek";

let s3 = new S3Client({
  accessKeyId: "YOUR_ACCESS_KEY_ID",
  secretAccessKey: "YOUR_SECRET_ACCESS_KEY",
  bucket: "my-bucket",
  region: "us-east-1",
});

let file = s3.file("hello.txt");
await file.write("Hello World", { type: "text/plain" });
console.log(await file.text()); // "Hello World"

let url = s3.presign("hello.txt", {
  method: "GET",
  expiresIn: 3600,
});
console.log(url);
```

The download link expires in one hour. Change `method` to `"PUT"` to generate an
upload link.

To connect to an S3-compatible service, add `endpoint` to the client
configuration. For example, for Cloudflare R2:

```ts
import { S3Client } from "snek";

let s3 = new S3Client({
  accessKeyId: "YOUR_ACCESS_KEY_ID",
  secretAccessKey: "YOUR_SECRET_ACCESS_KEY",
  bucket: "my-bucket",
  region: "auto",
  endpoint: "https://YOUR_ACCOUNT_ID.r2.cloudflarestorage.com",
});

console.log(await s3.file("hello.txt").text());
```

<h2 id="cli">Command-line arguments</h2>

You can access command-line arguments through `argv`.

```ts
import { argv } from "snek";

console.log(argv); // [ SNEK_PATH, SCRIPT_PATH, "--hello", "world" ]
```

We provide `Cli` to parse command-line arguments. Its API is inspired by
[cac](https://github.com/cacjs/cac). Here is how to use it:

```ts
import { Cli } from "snek";

const cli = new Cli();
cli.option('--type [type]', 'Choose a project type', {
  default: 'node',
});
cli.option('--name <name>', 'Provide your name');

// Display help message when `-h` or `--help` appears.
cli.help();

// Display version number when `-v` or `--version` appears.
cli.version('0.0.0');

const parsed = cli.parse();

console.log(parsed);
```

You can then interact with the script like this.

```sh
snek app.ts --type web --name Alice
snek app.ts --help
snek app.ts --version
snek app.ts -- --name
```

`cli.parse()` returns an object with these fields:

- `args`: an array of strings containing positional arguments.
- `options`: an object containing the parsed options.

Here are examples of the parsing results:

```
$ snek foobar.ts --type web --name Alice
{ args: [], options: { type: 'web', name: 'Alice' } }

$ snek foobar.ts
{ args: [], options: { type: 'node' } }

$ snek foobar.ts --type
{ args: [], options: { type: true } }

$ snek foobar.ts -- --name
{ args: ['--name'], options: { type: 'node' } }
```

<h2 id="file">Working with local files</h2>

```ts
import { file } from "snek";

let notes = file("notes.txt");
await notes.write("Hello\n");
await notes.append("Snek\n");
console.log(await notes.text());
console.log(await notes.exists());
```

Use the `file` function to create a file object and interact with it.

<h2 id="process">Process information</h2>

```ts
import { process } from "snek";

console.log(process.cwd());
process.env.APP_MODE = "development";
process.exitCode = 0;
```

The following properties and methods are supported:

- `process.argv`: Command-line argument array. `process.argv[0]` is the path to
  the Snek executable and `process.argv[1]` is the absolute script path.
- `process.execPath`: Absolute path to the Snek executable.
- `process.pid`: Current process PID.
- `process.platform`: Operating system name, such as `"darwin"`, `"linux"`, or
  `"win32"`.
- `process.arch`: CPU architecture, such as `"x64"`, `"arm64"`, or `"ia32"`.
- `process.env`: Environment variable object.
- `process.cwd()`: Returns the absolute path of the script’s current working
  directory.
- `process.chdir(path)`: Changes the script’s working directory.
- `process.exitCode`: Exit code used when the script finishes execution
  normally.
- `process.exit(code?)`: Terminates the process immediately.

<h2 id="import-meta">Script metadata</h2>

Use `import.meta` to access script metadata. Supported properties:

- `import.meta.dir`: Absolute path of the directory containing the script file.
- `import.meta.file`: Script filename, such as `"app.ts"`.
- `import.meta.path`: Absolute path of the script file.
- `import.meta.url`: The script file’s `file:` URL.

<h2 id="semver">Version numbers</h2>

```ts
import { Semver } from "snek";

let version = new Semver("1.2.3");
console.log(version.bump("patch").toString()); // "1.2.4"
console.log(version.bump("preminor", "beta").toString()); // "1.3.0-beta.1"
console.log(version.toString()); // "1.2.3"
```

The `Semver` object supports parsing and manipulating version numbers.
