# Snek

Snek は、TypeScript ランタイムインターフェースを備えた実用的なツール集です。

次のスクリプトを例に説明します。

```ts
import { $ } from "snek";

let output = await $`echo "Hello World"`.text();
console.log(JSON.stringify(output));
```

このスクリプトは `echo "Hello World"` コマンドを実行し、標準出力を変数 `output`
に格納します。その後、`JSON` や `console` などでさらに処理できます。

## LLM.txt

エージェントの場合は、[llm.txt](./llm.txt) を参照してください。

## インストール

次のコマンドを実行してインストールします。

```bash
curl -fsSL https://peterlits.net/snek/install.sh | bash
```

デフォルトでは、`~/.local/bin/` にインストールされます。

## リファレンス

[リファレンス](./reference.md)
