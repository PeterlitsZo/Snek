# Snek

Snek es una colección de herramientas prácticas que ofrece una interfaz de
ejecución para TypeScript.

Considera el siguiente script:

```ts
import { $ } from "snek";

let output = await $`echo "Hello World"`.text();
console.log(JSON.stringify(output));
```

El script ejecuta el comando `echo "Hello World"`, captura la salida estándar y
la guarda en la variable `output`. Después, puedes usar `JSON`, `console` y
otras herramientas para procesarla.

## LLM.txt

Si eres un agente, consulta [llm.txt](./llm.txt).

## Instalación

Ejecuta el siguiente comando para instalar Snek:

```bash
curl -fsSL https://peterlits.net/snek/install.sh | bash
```

De forma predeterminada, se instala en `~/.local/bin/`.

## Referencia

[Referencia](./reference.md)
