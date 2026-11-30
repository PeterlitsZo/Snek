# Snek

Snek is a collection of practical tools that provides a TypeScript runtime
interface.

Consider the following script:

```ts
import { $ } from "snek";

let output = await $`echo "Hello World"`.text();
console.log(JSON.stringify(output));
```

The script runs the `echo "Hello World"` command, captures its standard output,
and stores it in the `output` variable. You can then use `JSON`, `console`, and
other tools to process it further.

## LLM.txt

If you are an agent, see [llm.txt](./llm.txt).

## Installation

Run the following command to install Snek:

```bash
curl -fsSL https://peterlits.net/snek/install.sh | bash
```

By default, Snek is installed in `~/.local/bin/`.

## Reference

[Reference](./reference.md)
