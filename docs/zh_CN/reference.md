# 参考

## 目录

- [HTTP 请求](#http)
- [控制台](#console)
- [执行命令](#run-command)
- [处理二进制数据](#binary-data)
- [访问 S3](#s3)
- [命令行参数](#cli)
- [本地文件交互](#file)
- [进程信息](#process)
- [脚本元信息](#import-meta)
- [版本号](#semver)

<h2 id="http">HTTP 请求</h2>

支持标准的 fetch API。

```ts
let response = await fetch("https://example.com");
if (!response.ok) throw new Error(`HTTP ${response.status}`);
console.log(await response.text());
```

<h2 id="console">控制台</h2>

支持标准的 console API。

```ts
console.log("Hello", { name: "Snek" });
console.time("work");
console.count("items");
console.timeEnd("work");
console.assert(1 + 1 === 2, "Unexpected result");
```

<h2 id="run-command">执行命令</h2>

直接执行命令，或用 `.text()` 拿到输出：

```ts
import { $ } from "snek";

await $`echo "Hello World"`;

let name = "Snek";
let output = await $`echo ${name}`.text();
console.log(output); // "Snek\n"
```

命令输出 JSON 时，可以直接解析：

```ts
import { $ } from "snek";

let data = await $`echo '{"name":"Snek"}'`.json<{ name: string }>();
console.log(data.name); // "Snek"
```

逐行读取输出：

```ts
import { $ } from "snek";

for await (let line of $`printf 'first\nsecond\n'`.lines()) {
  console.log(line); // "first", then "second"
}
```

<h2 id="binary-data">处理二进制数据</h2>

`Buffer` 可以按字节修改；`Blob` 保存创建时的数据，不随原始 buffer 改变：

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

<h2 id="s3">访问 S3</h2>

填入自己的凭据和存储桶名称，就可以读写对象：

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

这里生成的下载链接一小时后过期。将 `method` 改成 `"PUT"` 可生成上传链接。

连接兼容 S3 的服务时，在客户端配置中添加 `endpoint`。例如 Cloudflare R2：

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

<h2 id="cli">命令行参数</h2>

你可以通过 `argv` 来获取命令行参数。

```ts
import { argv } from "snek";

console.log(argv); // [ SNEK_PATH, SCRIPT_PATH, "--hello", "world" ]
```

我们提供 `Cli` 用于解析命令行参数。它的 API 参考
[cac](https://github.com/cacjs/cac)，你可以这样使用它：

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

之后我们可以这样和它交互。

```sh
snek app.ts --type web --name Alice
snek app.ts --help
snek app.ts --version
snek app.ts -- --name
```

`cli.parse()` 返回一个对象，包括字段：

- `args`。位置参数组成的字符串数组。
- `options`。解析后的选项对象。

这里为对应解析的例子：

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

<h2 id="file">本地文件交互</h2>

```ts
import { file } from "snek";

let notes = file("notes.txt");
await notes.write("Hello\n");
await notes.append("Snek\n");
console.log(await notes.text());
console.log(await notes.exists());
```

可以通过 `file` 函数创建对应的文件对象并交互。

<h2 id="process">进程信息</h2>

```ts
import { process } from "snek";

console.log(process.cwd());
process.env.APP_MODE = "development";
process.exitCode = 0;
```

支持如下属性和方法：

- `process.argv`。命令行参数数组，其中 `process.argv[0]` 为 Snek 可执行文件路
  径，而 `process.argv[1]` 为脚本绝对路径。
- `process.execPath`。Snek 可执行文件的绝对路径。
- `process.pid`。当前进程 PID。
- `process.platform`。操作系统名称，例如 `"darwin"`、`"linux"`、`"win32"`。
- `process.arch`。CPU 架构，例如 `"x64"`、`"arm64"`、`"ia32"`。
- `process.env`。环境变量对象。
- `process.cwd()`。返回当前脚本工作目录的绝对路径。
- `process.chdir(path)`。切换脚本工作目录。
- `process.exitCode`。脚本正常执行结束时的退出码。
- `process.exit(code?)`。立即结束进程。

<h2 id="import-meta">脚本元信息</h2>

通过 `import.meta` 可以获取脚本的元信息。支持：

- `import.meta.dir`。脚本文件所在目录的绝对路径。
- `import.meta.file`。脚本文件名，例如 `"app.ts"`。
- `import.meta.path`。脚本文件的绝对路径。
- `import.meta.url`。脚本文件的 `file:` URL。

<h2 id="semver">版本号</h2>

```ts
import { Semver } from "snek";

let version = new Semver("1.2.3");
console.log(version.bump("patch").toString()); // "1.2.4"
console.log(version.bump("preminor", "beta").toString()); // "1.3.0-beta.1"
console.log(version.toString()); // "1.2.3"
```

提供 `Semver` 对象，支持解析和操作版本号。
