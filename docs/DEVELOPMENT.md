# Desenvolvimento

## Pré-requisitos
- Node.js 20+
- Rust estável (`rustup`)
- Dependências do Tauri: https://v2.tauri.app/start/prerequisites/

## Comandos
| Comando | Descrição |
| --- | --- |
| `npm run tauri dev` | App em modo desenvolvimento com hot reload |
| `npm run dev` | Só a interface no navegador (sem backend; mostra estados vazios) |
| `npm run typecheck` | Verificação de tipos |
| `npm run tauri build` | Gera os instaladores da plataforma atual |
| `cd src-tauri && cargo test` | Testes do backend |

## Motores em desenvolvimento
Em builds de debug, o app também procura yt-dlp, FFmpeg, FFprobe e Deno no `PATH`. No macOS:

```bash
brew install yt-dlp ffmpeg deno
```

Builds de release usam os binários empacotados ou instalados pelo app. O yt-dlp oficial inclui o EJS, e o Kliqo passa o caminho do Deno ao executar o motor. No modo de desenvolvimento, distribuições alternativas do yt-dlp podem exigir a instalação do EJS conforme a [documentação do projeto](https://github.com/yt-dlp/yt-dlp/wiki/EJS).

## Dados locais
Banco, motores atualizados e logs ficam no diretório de dados do app (`com.kliqo.downloader`). O caminho aparece em **Sobre**.

## Compilação com motores incluídos

Na raiz do projeto, compile o frontend e prepare os motores para o target Rust nativo. Exemplo em um Mac Intel:

```bash
npm run build
npm run engines:prepare -- x86_64-apple-darwin
npm run tauri -- build --config src-tauri/tauri.sidecars.conf.json --bundles app
```

Use `aarch64-apple-darwin` em Apple Silicon, `x86_64-pc-windows-msvc` em Windows x64, `x86_64-unknown-linux-gnu` em Linux x64 ou `aarch64-unknown-linux-gnu` em Linux ARM64. O instalador reutilizado pelo preparador verifica SHA-256 e grava os binários por arquitetura em `src-tauri/binaries/`.
