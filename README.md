English | [简体中文](./docs/zh_CN/index.md) |
[繁體中文](./docs/zh_TW/index.md) | [日本語](./docs/ja_JP/index.md) |
[한국어](./docs/ko_KR/index.md) | [Español](./docs/es_ES/index.md) |
[Français](./docs/fr_FR/index.md) | [Deutsch](./docs/de_DE/index.md) |
[Português (Brasil)](./docs/pt_BR/index.md)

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

If you are an agent, see [llm.txt](./docs/en_US/llm.txt).

## Installation

Run the following command to install Snek:

```bash
curl -fsSL https://peterlits.net/snek/install.sh | bash
```

By default, Snek is installed in `~/.local/bin/`.

## Reference

[Reference](./docs/en_US/reference.md)

