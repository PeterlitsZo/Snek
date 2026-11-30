# Snek

Snek é uma coleção de ferramentas práticas que oferece uma interface de execução
para TypeScript.

Considere o seguinte script:

```ts
import { $ } from "snek";

let output = await $`echo "Hello World"`.text();
console.log(JSON.stringify(output));
```

O script executa o comando `echo "Hello World"`, captura a saída padrão e a
armazena na variável `output`. Depois, você pode usar `JSON`, `console` e outras
ferramentas para processá-la.

## LLM.txt

Se você é um agente, consulte [llm.txt](./llm.txt).

## Instalação

Execute o seguinte comando para instalar o Snek:

```bash
curl -fsSL https://peterlits.net/snek/install.sh | bash
```

Por padrão, o Snek é instalado em `~/.local/bin/`.

## Referência

[Referência](./reference.md)
