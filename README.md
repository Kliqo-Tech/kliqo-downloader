# Kliqo Downloader

> Your media. Your way.

Aplicação desktop multiplataforma (Windows, macOS Intel/Apple Silicon e Linux) para download e conversão de mídias, com processamento **100% local** — sem servidor, sem cadastro, sem telemetria.

Construída com **Tauri 2 + Rust** no backend e **Vue 3 + TypeScript + Tailwind + shadcn-vue** na interface. Os motores de processamento são o **yt-dlp**, o **FFmpeg/FFprobe** e o **Deno**, disponíveis pelo instalador do app ou pelo perfil de compilação com motores incluídos.

## Estado atual — v0.1.0

- Estrutura do projeto e arquitetura em camadas (frontend e Rust)
- Layout principal com sidebar retrátil (⌘B / Ctrl+B), tema claro/escuro/sistema
- Internacionalização: português, inglês e espanhol
- SQLite com migrations versionadas (todas as tabelas do modelo de dados)
- Configurações persistidas e validadas no backend
- Dashboard com indicadores reais lidos do banco
- Detecção e verificação de versão dos motores
- Validação de URLs no backend (RNF006)

Na **Visão geral**, baixe mídias em MP4 ou MP3. Em **Playlists**, consulte um link, selecione os vídeos e adicione-os à fila. A tela **Downloads** mostra o progresso e permite cancelar tarefas. O **Histórico** tem busca e filtro por status. Em **Configurações**, escolha o destino, o limite simultâneo e se deseja ativar a detecção de links copiados. Veja [docs/ROADMAP.md](docs/ROADMAP.md).

## Desenvolvimento

Requisitos: Node.js 20+, Rust estável e as [dependências do Tauri](https://v2.tauri.app/start/prerequisites/) para o seu sistema.

```bash
npm install
npm run tauri dev
```

Mais detalhes em [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) e [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Compilação para distribuição

Instale os pré-requisitos da seção de desenvolvimento no sistema para o qual deseja gerar o pacote. Na raiz do projeto, rode `npm ci` e depois o comando do formato desejado.

| Sistema | Formato | Comando | Saída em `src-tauri/target/release/bundle/` |
| --- | --- | --- | --- |
| macOS | Aplicativo `.app` | `npm run tauri -- build --bundles app` | `macos/Kliqo Downloader.app` |
| macOS | Imagem de disco `.dmg` | `npm run tauri -- build --bundles dmg` | `dmg/` |
| Windows | Instalador NSIS `.exe` | `npm run tauri -- build --bundles nsis` | `nsis/` |
| Windows | Instalador `.msi` | `npm run tauri -- build --bundles msi` | `msi/` |
| Linux | Pacote `.deb` (Debian e Ubuntu) | `npm run tauri -- build --bundles deb` | `deb/` |
| Linux | Pacote `.rpm` (Fedora e distribuições compatíveis) | `npm run tauri -- build --bundles rpm` | `rpm/` |
| Linux | `.AppImage` | `npm run tauri -- build --bundles appimage` | `appimage/` |

No macOS, o comando usa a arquitetura padrão do Rust instalado. Para gerar um único `.app` compatível com Intel e Apple Silicon, rode no macOS:

```bash
rustup target add x86_64-apple-darwin aarch64-apple-darwin
npm run tauri -- build --target universal-apple-darwin --bundles app
```

O aplicativo universal fica em `src-tauri/target/universal-apple-darwin/release/bundle/macos/Kliqo Downloader.app`. Consulte a [documentação de distribuição do Tauri](https://v2.tauri.app/distribute/) para detalhes sobre os formatos.

## Uso responsável

Use o Kliqo apenas para conteúdos cujo download seja autorizado. O Kliqo não contorna DRM nem controles de acesso.
