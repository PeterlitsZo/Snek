# Referencia

## Índice

- [Solicitudes HTTP](#http)
- [Consola](#console)
- [Ejecutar comandos](#run-command)
- [Trabajar con datos binarios](#binary-data)
- [Acceder a S3](#s3)
- [Argumentos de línea de comandos](#cli)
- [Trabajar con archivos locales](#file)
- [Información del proceso](#process)
- [Metadatos del script](#import-meta)
- [Números de versión](#semver)

<h2 id="http">Solicitudes HTTP</h2>

Compatible con la API fetch estándar.

```ts
let response = await fetch("https://example.com");
if (!response.ok) throw new Error(`HTTP ${response.status}`);
console.log(await response.text());
```

<h2 id="console">Consola</h2>

Compatible con la API console estándar.

```ts
console.log("Hello", { name: "Snek" });
console.time("work");
console.count("items");
console.timeEnd("work");
console.assert(1 + 1 === 2, "Unexpected result");
```

<h2 id="run-command">Ejecutar comandos</h2>

Ejecuta un comando o usa `.text()` para obtener su salida:

```ts
import { $ } from "snek";

await $`echo "Hello World"`;

let name = "Snek";
let output = await $`echo ${name}`.text();
console.log(output); // "Snek\n"
```

Si el comando devuelve JSON, puedes analizarlo directamente:

```ts
import { $ } from "snek";

let data = await $`echo '{"name":"Snek"}'`.json<{ name: string }>();
console.log(data.name); // "Snek"
```

Lee la salida línea por línea:

```ts
import { $ } from "snek";

for await (let line of $`printf 'first\nsecond\n'`.lines()) {
  console.log(line); // "first", then "second"
}
```

<h2 id="binary-data">Trabajar con datos binarios</h2>

Puedes modificar un `Buffer` byte a byte. Un `Blob` conserva los datos de su
creación, aunque cambie el buffer original:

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

<h2 id="s3">Acceder a S3</h2>

Introduce tus credenciales y el nombre del bucket para leer y escribir objetos:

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

El enlace de descarga caduca en una hora. Cambia `method` a `"PUT"` para generar
un enlace de subida.

Para conectar con un servicio compatible con S3, añade `endpoint` a la
configuración del cliente. Por ejemplo, para Cloudflare R2:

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

<h2 id="cli">Argumentos de línea de comandos</h2>

Puedes obtener los argumentos de línea de comandos mediante `argv`.

```ts
import { argv } from "snek";

console.log(argv); // [ SNEK_PATH, SCRIPT_PATH, "--hello", "world" ]
```

Ofrecemos `Cli` para analizar los argumentos de línea de comandos. Su API se basa en
[cac](https://github.com/cacjs/cac) y puedes usarla así:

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

Después, puedes interactuar con el script así.

```sh
snek app.ts --type web --name Alice
snek app.ts --help
snek app.ts --version
snek app.ts -- --name
```

`cli.parse()` devuelve un objeto con estos campos:

- `args`: un array de cadenas con los argumentos posicionales.
- `options`: un objeto con las opciones analizadas.

Ejemplos de los resultados del análisis:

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

<h2 id="file">Trabajar con archivos locales</h2>

```ts
import { file } from "snek";

let notes = file("notes.txt");
await notes.write("Hello\n");
await notes.append("Snek\n");
console.log(await notes.text());
console.log(await notes.exists());
```

Puedes crear un objeto de archivo con la función `file` e interactuar con él.

<h2 id="process">Información del proceso</h2>

```ts
import { process } from "snek";

console.log(process.cwd());
process.env.APP_MODE = "development";
process.exitCode = 0;
```

Se admiten las siguientes propiedades y métodos:

- `process.argv`: Array de argumentos de línea de comandos. `process.argv[0]` es
  la ruta del ejecutable de Snek y `process.argv[1]` es la ruta absoluta del
  script.
- `process.execPath`: Ruta absoluta del ejecutable de Snek.
- `process.pid`: PID del proceso actual.
- `process.platform`: Nombre del sistema operativo, por ejemplo `"darwin"`,
  `"linux"` o `"win32"`.
- `process.arch`: Arquitectura de CPU, por ejemplo `"x64"`, `"arm64"` o
  `"ia32"`.
- `process.env`: Objeto de variables de entorno.
- `process.cwd()`: Devuelve la ruta absoluta del directorio de trabajo actual
  del script.
- `process.chdir(path)`: Cambia el directorio de trabajo del script.
- `process.exitCode`: Código de salida cuando el script termina su ejecución
  normalmente.
- `process.exit(code?)`: Termina el proceso inmediatamente.

<h2 id="import-meta">Metadatos del script</h2>

Puedes obtener los metadatos del script mediante `import.meta`. Se admiten:

- `import.meta.dir`: Ruta absoluta del directorio que contiene el script.
- `import.meta.file`: Nombre del archivo del script, por ejemplo `"app.ts"`.
- `import.meta.path`: Ruta absoluta del archivo del script.
- `import.meta.url`: URL `file:` del archivo del script.

<h2 id="semver">Números de versión</h2>

```ts
import { Semver } from "snek";

let version = new Semver("1.2.3");
console.log(version.bump("patch").toString()); // "1.2.4"
console.log(version.bump("preminor", "beta").toString()); // "1.3.0-beta.1"
console.log(version.toString()); // "1.2.3"
```

Ofrecemos el objeto `Semver` para analizar y manipular números de versión.
