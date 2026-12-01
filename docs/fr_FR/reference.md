# Référence

## Table des matières

- [Requêtes HTTP](#http)
- [Console](#console)
- [Exécuter des commandes](#run-command)
- [Manipuler des données binaires](#binary-data)
- [Accéder à S3](#s3)
- [Arguments de ligne de commande](#cli)
- [Manipuler des fichiers locaux](#file)
- [Informations sur le processus](#process)
- [Numéros de version](#semver)

<h2 id="http">Requêtes HTTP</h2>

L’API fetch standard est prise en charge.

```ts
let response = await fetch("https://example.com");
if (!response.ok) throw new Error(`HTTP ${response.status}`);
console.log(await response.text());
```

<h2 id="console">Console</h2>

L’API console standard est prise en charge.

```ts
console.log("Hello", { name: "Snek" });
console.time("work");
console.count("items");
console.timeEnd("work");
console.assert(1 + 1 === 2, "Unexpected result");
```

<h2 id="run-command">Exécuter des commandes</h2>

Exécutez une commande ou récupérez sa sortie avec `.text()` :

```ts
import { $ } from "snek";

await $`echo "Hello World"`;

let name = "Snek";
let output = await $`echo ${name}`.text();
console.log(output); // "Snek\n"
```

Si la commande produit du JSON, vous pouvez le parser directement :

```ts
import { $ } from "snek";

let data = await $`echo '{"name":"Snek"}'`.json<{ name: string }>();
console.log(data.name); // "Snek"
```

Lisez la sortie ligne par ligne :

```ts
import { $ } from "snek";

for await (let line of $`printf 'first\nsecond\n'`.lines()) {
  console.log(line); // "first", then "second"
}
```

<h2 id="binary-data">Manipuler des données binaires</h2>

Un `Buffer` est modifiable octet par octet. Un `Blob` conserve les données de sa
création, même si le buffer original change :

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

<h2 id="s3">Accéder à S3</h2>

Renseignez vos identifiants et le nom du bucket pour lire et écrire des objets :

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

Ce lien de téléchargement expire après une heure. Passez `method` à `"PUT"` pour
générer un lien d’envoi.

Pour un service compatible S3, ajoutez `endpoint` à la configuration du client.
Par exemple, pour Cloudflare R2 :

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

<h2 id="cli">Arguments de ligne de commande</h2>

Vous pouvez accéder aux arguments de ligne de commande avec `argv`.

```ts
import { argv } from "snek";

console.log(argv); // [ SNEK_PATH, SCRIPT_PATH, "--hello", "world" ]
```

Nous proposons `Cli` pour analyser les arguments de ligne de commande. Son API s’inspire de
[cac](https://github.com/cacjs/cac). Voici comment l’utiliser :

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

Vous pouvez ensuite utiliser le script ainsi.

```sh
snek app.ts --type web --name Alice
snek app.ts --help
snek app.ts --version
snek app.ts -- --name
```

<h2 id="file">Manipuler des fichiers locaux</h2>

```ts
import { file } from "snek";

let notes = file("notes.txt");
await notes.write("Hello\n");
await notes.append("Snek\n");
console.log(await notes.text());
console.log(await notes.exists());
```

Vous pouvez créer un objet fichier avec la fonction `file` et le manipuler.

<h2 id="process">Informations sur le processus</h2>

```ts
import { process } from "snek";

console.log(process.cwd());
process.env.APP_MODE = "development";
process.exitCode = 0;
```

Vous pouvez obtenir des informations sur le processus avec l’objet `process`.

<h2 id="semver">Numéros de version</h2>

```ts
import { Semver } from "snek";

let version = new Semver("1.2.3");
console.log(version.bump("patch").toString()); // "1.2.4"
console.log(version.bump("preminor", "beta").toString()); // "1.3.0-beta.1"
console.log(version.toString()); // "1.2.3"
```

L’objet `Semver` permet d’analyser et de manipuler les numéros de version.
