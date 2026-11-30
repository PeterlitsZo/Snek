# Snek

Snek은 TypeScript 런타임 인터페이스를 제공하는 실용적인 도구 모음입니다.

다음 스크립트를 예로 들어 보겠습니다:

```ts
import { $ } from "snek";

let output = await $`echo "Hello World"`.text();
console.log(JSON.stringify(output));
```

이 스크립트는 `echo "Hello World"` 명령을 실행하고 표준 출력을 캡처하여 `output`
변수에 저장합니다. 이후 `JSON`, `console` 등을 사용해 추가로 처리할 수 있습니다.

## LLM.txt

에이전트라면 [llm.txt](./llm.txt)를 참고하세요.

## 설치

다음 명령을 실행하여 설치합니다:

```bash
curl -fsSL https://peterlits.net/snek/install.sh | bash
```

기본적으로 `~/.local/bin/`에 설치됩니다.

## 레퍼런스

[레퍼런스](./reference.md)
