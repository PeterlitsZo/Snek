# Snek

Snek 是一系列實用的工具集，並提供了 TypeScript 執行階段介面。

以下列腳本為例：

```ts
import { $ } from "snek";

let output = await $`echo "Hello World"`.text();
console.log(JSON.stringify(output));
```

它會執行 `echo "Hello World"` 命令，擷取標準輸出並存入變數 `output` 中。接著，你
可以使用 `JSON`、`console` 等進一步處理。

## LLM.txt

如果你是 agent，請參閱 [llm.txt](./llm.txt)。

## 安裝

執行以下命令完成安裝：

```bash
curl -fsSL https://peterlits.net/snek/install.sh | bash
```

預設情況下，它會安裝到 `~/.local/bin/` 下。

## 參考

[參考](./reference.md)
