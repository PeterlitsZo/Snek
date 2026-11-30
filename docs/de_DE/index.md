# Snek

Snek ist eine Sammlung praktischer Werkzeuge mit einer
TypeScript-Laufzeitschnittstelle.

Betrachten wir das folgende Skript:

```ts
import { $ } from "snek";

let output = await $`echo "Hello World"`.text();
console.log(JSON.stringify(output));
```

Das Skript führt den Befehl `echo "Hello World"` aus, erfasst die
Standardausgabe und speichert sie in der Variablen `output`. Anschließend kannst
du sie mit `JSON`, `console` und anderen Werkzeugen weiterverarbeiten.

## LLM.txt

Wenn du ein Agent bist, lies [llm.txt](./llm.txt).

## Installation

Führe den folgenden Befehl aus, um Snek zu installieren:

```bash
curl -fsSL https://peterlits.net/snek/install.sh | bash
```

Standardmäßig wird Snek unter `~/.local/bin/` installiert.

## Referenz

[Referenz](./reference.md)
