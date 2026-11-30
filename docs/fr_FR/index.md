# Snek

Snek est un ensemble d’outils pratiques offrant une interface d’exécution
TypeScript.

Prenons le script suivant :

```ts
import { $ } from "snek";

let output = await $`echo "Hello World"`.text();
console.log(JSON.stringify(output));
```

Ce script exécute la commande `echo "Hello World"`, capture la sortie standard
et la stocke dans la variable `output`. Vous pouvez ensuite utiliser `JSON`,
`console` ou d’autres outils pour la traiter.

## LLM.txt

Si vous êtes un agent, consultez [llm.txt](./llm.txt).

## Installation

Exécutez la commande suivante pour installer Snek :

```bash
curl -fsSL https://peterlits.net/snek/install.sh | bash
```

Par défaut, Snek est installé dans `~/.local/bin/`.

## Référence

[Référence](./reference.md)
