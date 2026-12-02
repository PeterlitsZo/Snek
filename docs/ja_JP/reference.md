# リファレンス

## 目次

- [HTTP リクエスト](#http)
- [コンソール](#console)
- [コマンドの実行](#run-command)
- [バイナリデータの操作](#binary-data)
- [S3 へのアクセス](#s3)
- [コマンドライン引数](#cli)
- [ローカルファイルの操作](#file)
- [プロセス情報](#process)
- [スクリプトのメタ情報](#import-meta)
- [バージョン番号](#semver)

<h2 id="http">HTTP リクエスト</h2>

標準の fetch API をサポートしています。

```ts
let response = await fetch("https://example.com");
if (!response.ok) throw new Error(`HTTP ${response.status}`);
console.log(await response.text());
```

<h2 id="console">コンソール</h2>

標準の console API をサポートしています。

```ts
console.log("Hello", { name: "Snek" });
console.time("work");
console.count("items");
console.timeEnd("work");
console.assert(1 + 1 === 2, "Unexpected result");
```

<h2 id="run-command">コマンドの実行</h2>

コマンドを実行するか、`.text()` で出力を取得します。

```ts
import { $ } from "snek";

await $`echo "Hello World"`;

let name = "Snek";
let output = await $`echo ${name}`.text();
console.log(output); // "Snek\n"
```

コマンドが JSON を出力する場合は、そのまま解析できます。

```ts
import { $ } from "snek";

let data = await $`echo '{"name":"Snek"}'`.json<{ name: string }>();
console.log(data.name); // "Snek"
```

出力を一行ずつ読み取ります。

```ts
import { $ } from "snek";

for await (let line of $`printf 'first\nsecond\n'`.lines()) {
  console.log(line); // "first", then "second"
}
```

<h2 id="binary-data">バイナリデータの操作</h2>

`Buffer` はバイト単位で変更できます。`Blob` は作成時のデータを保持し、元の
buffer を変更しても影響を受けません。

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

<h2 id="s3">S3 へのアクセス</h2>

自分の認証情報とバケット名を設定すると、オブジェクトを読み書きできます。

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

このダウンロードリンクは 1 時間後に期限切れになります。`method` を `"PUT"` にす
ると、アップロードリンクを生成できます。

S3 互換サービスに接続するには、クライアント設定に `endpoint` を追加します。
Cloudflare R2 の場合：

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

<h2 id="cli">コマンドライン引数</h2>

`argv` でコマンドライン引数を取得できます。

```ts
import { argv } from "snek";

console.log(argv); // [ SNEK_PATH, SCRIPT_PATH, "--hello", "world" ]
```

コマンドライン引数を解析するために `Cli` を提供しています。API は
[cac](https://github.com/cacjs/cac) を参考にしており、次のように使用できます。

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

次のように実行できます。

```sh
snek app.ts --type web --name Alice
snek app.ts --help
snek app.ts --version
snek app.ts -- --name
```

`cli.parse()` は次のフィールドを持つオブジェクトを返します。

- `args`。位置引数の文字列配列。
- `options`。解析されたオプションのオブジェクト。

解析結果の例：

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

<h2 id="file">ローカルファイルの操作</h2>

```ts
import { file } from "snek";

let notes = file("notes.txt");
await notes.write("Hello\n");
await notes.append("Snek\n");
console.log(await notes.text());
console.log(await notes.exists());
```

`file` 関数でファイルオブジェクトを作成し、操作できます。

<h2 id="process">プロセス情報</h2>

```ts
import { process } from "snek";

console.log(process.cwd());
process.env.APP_MODE = "development";
process.exitCode = 0;
```

次のプロパティとメソッドをサポートしています。

- `process.argv`: コマンドライン引数の配列。`process.argv[0]` は Snek 実行ファイ
  ルのパス、`process.argv[1]` はスクリプトの絶対パスです。
- `process.execPath`: Snek 実行ファイルの絶対パス。
- `process.pid`: 現在のプロセスの PID。
- `process.platform`: OS 名。例：`"darwin"`、`"linux"`、`"win32"`。
- `process.arch`: CPU アーキテクチャ。例：`"x64"`、`"arm64"`、`"ia32"`。
- `process.env`: 環境変数のオブジェクト。
- `process.cwd()`: 現在のスクリプトの作業ディレクトリの絶対パスを返します。
- `process.chdir(path)`: スクリプトの作業ディレクトリを変更します。
- `process.exitCode`: スクリプトが正常に実行を終えたときの終了コード。
- `process.exit(code?)`: プロセスを直ちに終了します。

<h2 id="import-meta">スクリプトのメタ情報</h2>

`import.meta` でスクリプトのメタ情報を取得できます。対応するプロパティ：

- `import.meta.dir`: スクリプトファイルがあるディレクトリの絶対パス。
- `import.meta.file`: スクリプトのファイル名。例：`"app.ts"`。
- `import.meta.path`: スクリプトファイルの絶対パス。
- `import.meta.url`: スクリプトファイルの `file:` URL。

<h2 id="semver">バージョン番号</h2>

```ts
import { Semver } from "snek";

let version = new Semver("1.2.3");
console.log(version.bump("patch").toString()); // "1.2.4"
console.log(version.bump("preminor", "beta").toString()); // "1.3.0-beta.1"
console.log(version.toString()); // "1.2.3"
```

バージョン番号の解析と操作に使える `Semver` オブジェクトを提供しています。
