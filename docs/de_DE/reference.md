# Referenz

## Inhaltsverzeichnis

- [HTTP-Anfragen](#http)
- [Konsole](#console)
- [Befehle ausführen](#run-command)
- [Binärdaten verarbeiten](#binary-data)
- [Auf S3 zugreifen](#s3)
- [Kommandozeilenargumente](#cli)
- [Mit lokalen Dateien arbeiten](#file)
- [Prozessinformationen](#process)
- [Skript-Metadaten](#import-meta)
- [Versionsnummern](#semver)

<h2 id="http">HTTP-Anfragen</h2>

Die standardmäßige fetch API wird unterstützt.

```ts
let response = await fetch("https://example.com");
if (!response.ok) throw new Error(`HTTP ${response.status}`);
console.log(await response.text());
```

<h2 id="console">Konsole</h2>

Die standardmäßige console API wird unterstützt.

```ts
console.log("Hello", { name: "Snek" });
console.time("work");
console.count("items");
console.timeEnd("work");
console.assert(1 + 1 === 2, "Unexpected result");
```

<h2 id="run-command">Befehle ausführen</h2>

Führe einen Befehl aus oder lies seine Ausgabe mit `.text()`:

```ts
import { $ } from "snek";

await $`echo "Hello World"`;

let name = "Snek";
let output = await $`echo ${name}`.text();
console.log(output); // "Snek\n"
```

Wenn der Befehl JSON ausgibt, kannst du es direkt parsen:

```ts
import { $ } from "snek";

let data = await $`echo '{"name":"Snek"}'`.json<{ name: string }>();
console.log(data.name); // "Snek"
```

Lies die Ausgabe zeilenweise:

```ts
import { $ } from "snek";

for await (let line of $`printf 'first\nsecond\n'`.lines()) {
  console.log(line); // "first", then "second"
}
```

<h2 id="binary-data">Binärdaten verarbeiten</h2>

Ein `Buffer` lässt sich byteweise ändern. Ein `Blob` behält die Daten vom
Zeitpunkt seiner Erstellung, auch wenn sich der ursprüngliche Buffer ändert:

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

<h2 id="s3">Auf S3 zugreifen</h2>

Trage deine Zugangsdaten und den Bucket-Namen ein, um Objekte zu lesen und zu
schreiben:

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

Der Download-Link läuft nach einer Stunde ab. Setze `method` auf `"PUT"`, um
einen Upload-Link zu erzeugen.

Für einen S3-kompatiblen Dienst ergänzt du `endpoint` in der
Client-Konfiguration. Zum Beispiel für Cloudflare R2:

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

<h2 id="cli">Kommandozeilenargumente</h2>

Mit `argv` kannst du die Kommandozeilenargumente abrufen.

```ts
import { argv } from "snek";

console.log(argv); // [ SNEK_PATH, SCRIPT_PATH, "--hello", "world" ]
```

Wir stellen `Cli` zum Parsen von Kommandozeilenargumenten bereit. Die API orientiert sich an
[cac](https://github.com/cacjs/cac). So kannst du sie verwenden:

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

Anschließend kannst du das Skript so aufrufen.

```sh
snek app.ts --type web --name Alice
snek app.ts --help
snek app.ts --version
snek app.ts -- --name
```

`cli.parse()` gibt ein Objekt mit folgenden Feldern zurück:

- `args`: ein String-Array mit den Positionsargumenten.
- `options`: ein Objekt mit den geparsten Optionen.

Beispiele für die Ergebnisse:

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

<h2 id="file">Mit lokalen Dateien arbeiten</h2>

```ts
import { file } from "snek";

let notes = file("notes.txt");
await notes.write("Hello\n");
await notes.append("Snek\n");
console.log(await notes.text());
console.log(await notes.exists());
```

Mit der Funktion `file` kannst du ein Dateiobjekt erstellen und damit arbeiten.

<h2 id="process">Prozessinformationen</h2>

```ts
import { process } from "snek";

console.log(process.cwd());
process.env.APP_MODE = "development";
process.exitCode = 0;
```

Folgende Eigenschaften und Methoden werden unterstützt:

- `process.argv`: Array der Kommandozeilenargumente. `process.argv[0]` ist der
  Pfad zur ausführbaren Snek-Datei und `process.argv[1]` der absolute
  Skriptpfad.
- `process.execPath`: Absoluter Pfad zur ausführbaren Snek-Datei.
- `process.pid`: PID des aktuellen Prozesses.
- `process.platform`: Name des Betriebssystems, zum Beispiel `"darwin"`,
  `"linux"` oder `"win32"`.
- `process.arch`: CPU-Architektur, zum Beispiel `"x64"`, `"arm64"` oder
  `"ia32"`.
- `process.env`: Objekt mit den Umgebungsvariablen.
- `process.cwd()`: Gibt den absoluten Pfad des aktuellen Arbeitsverzeichnisses
  des Skripts zurück.
- `process.chdir(path)`: Wechselt das Arbeitsverzeichnis des Skripts.
- `process.exitCode`: Exit-Code, wenn das Skript seine Ausführung regulär
  beendet.
- `process.exit(code?)`: Beendet den Prozess sofort.

<h2 id="import-meta">Skript-Metadaten</h2>

Mit `import.meta` kannst du die Metadaten des Skripts abrufen. Unterstützt
werden:

- `import.meta.dir`: Absoluter Pfad des Verzeichnisses, das die Skriptdatei
  enthält.
- `import.meta.file`: Dateiname des Skripts, zum Beispiel `"app.ts"`.
- `import.meta.path`: Absoluter Pfad der Skriptdatei.
- `import.meta.url`: `file:`-URL der Skriptdatei.

<h2 id="semver">Versionsnummern</h2>

```ts
import { Semver } from "snek";

let version = new Semver("1.2.3");
console.log(version.bump("patch").toString()); // "1.2.4"
console.log(version.bump("preminor", "beta").toString()); // "1.3.0-beta.1"
console.log(version.toString()); // "1.2.3"
```

Das Objekt `Semver` ermöglicht das Parsen und Bearbeiten von Versionsnummern.
