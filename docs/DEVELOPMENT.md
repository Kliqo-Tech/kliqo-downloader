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

Builds de release usam apenas os binários empacotados ou gerenciados pelo app (script `scripts/setup-binaries.ts`, Sprint 02).

## Dados locais
Banco, motores atualizados e logs ficam no diretório de dados do app (`com.kliqo.downloader`). O caminho aparece em **Sobre**.
