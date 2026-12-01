# 參考

## 目錄

- [HTTP 請求](#http)
- [主控台](#console)
- [執行命令](#run-command)
- [處理二進位資料](#binary-data)
- [存取 S3](#s3)
- [命令列參數](#cli)
- [本機檔案互動](#file)
- [處理程序資訊](#process)
- [版本號](#semver)

<h2 id="http">HTTP 請求</h2>

支援標準的 fetch API。

```ts
let response = await fetch("https://example.com");
if (!response.ok) throw new Error(`HTTP ${response.status}`);
console.log(await response.text());
```

<h2 id="console">主控台</h2>

支援標準的 console API。

```ts
console.log("Hello", { name: "Snek" });
console.time("work");
console.count("items");
console.timeEnd("work");
console.assert(1 + 1 === 2, "Unexpected result");
```

<h2 id="run-command">執行命令</h2>

直接執行命令，或用 `.text()` 取得輸出：

```ts
import { $ } from "snek";

await $`echo "Hello World"`;

let name = "Snek";
let output = await $`echo ${name}`.text();
console.log(output); // "Snek\n"
```

命令輸出 JSON 時，可以直接解析：

```ts
import { $ } from "snek";

let data = await $`echo '{"name":"Snek"}'`.json<{ name: string }>();
console.log(data.name); // "Snek"
```

逐行讀取輸出：

```ts
import { $ } from "snek";

for await (let line of $`printf 'first\nsecond\n'`.lines()) {
  console.log(line); // "first", then "second"
}
```

<h2 id="binary-data">處理二進位資料</h2>

`Buffer` 可以逐位元組修改；`Blob` 保留建立時的資料，不隨原始 buffer 改變：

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

<h2 id="s3">存取 S3</h2>

填入自己的憑證和儲存桶名稱，就可以讀寫物件：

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

這裡產生的下載連結一小時後到期。將 `method` 改成 `"PUT"` 可產生上傳連結。

連接相容 S3 的服務時，在用戶端設定中加入 `endpoint`。例如 Cloudflare R2：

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

<h2 id="cli">命令列參數</h2>

你可以透過 `argv` 取得命令列參數。

```ts
import { argv } from "snek";

console.log(argv); // [ SNEK_PATH, SCRIPT_PATH, "--hello", "world" ]
```

我們提供 `Cli` 用於解析命令列參數。它的 API 參考
[cac](https://github.com/cacjs/cac)，你可以這樣使用它：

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

接著我們可以這樣與它互動。

```sh
snek app.ts --type web --name Alice
snek app.ts --help
snek app.ts --version
snek app.ts -- --name
```

<h2 id="file">本機檔案互動</h2>

```ts
import { file } from "snek";

let notes = file("notes.txt");
await notes.write("Hello\n");
await notes.append("Snek\n");
console.log(await notes.text());
console.log(await notes.exists());
```

可以透過 `file` 函式建立對應的檔案物件並與之互動。

<h2 id="process">處理程序資訊</h2>

```ts
import { process } from "snek";

console.log(process.cwd());
process.env.APP_MODE = "development";
process.exitCode = 0;
```

可以透過 `process` 物件取得處理程序相關資訊。

<h2 id="semver">版本號</h2>

```ts
import { Semver } from "snek";

let version = new Semver("1.2.3");
console.log(version.bump("patch").toString()); // "1.2.4"
console.log(version.bump("preminor", "beta").toString()); // "1.3.0-beta.1"
console.log(version.toString()); // "1.2.3"
```

提供 `Semver` 物件，支援解析和操作版本號。
