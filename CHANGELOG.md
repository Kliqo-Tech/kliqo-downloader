# Changelog

Formato baseado em [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/); versões seguem [SemVer](https://semver.org/lang/pt-BR/).

## [Não lançado]

### Adicionado
- Fila persistente com limite de simultaneidade, cancelamento e recuperação de downloads interrompidos.
- Consulta de playlists, seleção de vídeos e subpasta automática por playlist.
- Filtros no Histórico, prevenção de duplicidade, logs diários, notificações nativas e detecção opt-in de links copiados.
- Perfil opcional de build com os quatro motores incluídos e preparador de sidecars com verificação SHA-256.
- Busca na lista de downloads e exclusão de arquivos com confirmação, preservando o registro no histórico.
- Downloads em MP4 incorporam a imagem de capa ao arquivo quando a fonte disponibiliza uma miniatura.
- Consulta de título e duração da mídia pelo yt-dlp antes de iniciar downloads individuais.
- Ações para abrir arquivos concluídos no aplicativo padrão ou mostrá-los na pasta, também na tela Downloads.
- Barra de progresso dos downloads individuais com dados do yt-dlp e indicação de processamento.
- Downloads individuais em MP4 e MP3 com execução local, registro de status e escolha entre pasta padrão e seleção de pasta a cada download.
- Fundação do projeto: Tauri 2, Vue 3, TypeScript, Vite, Tailwind CSS 4 e componentes no padrão shadcn-vue.
- Backend Rust em camadas: `domain`, `services`, `repositories`, `infrastructure`, `commands`.
- SQLite com migrations versionadas e esquema inicial (`downloads`, `download_attempts`, `playlists`, `playlist_items`, `conversion_jobs`, `settings`, `engine_versions`).
- Layout com barra de título integrada, sidebar retrátil e páginas: Visão geral, Downloads, Playlists, Histórico, Conversor, Configurações e Sobre.
- Temas claro, escuro e automático.
- Internacionalização (pt-BR, en, es).
- Configurações com lista de chaves permitidas e validação no backend.
- Detecção dos motores (yt-dlp, FFmpeg, FFprobe, Deno) e registro das versões.
- Validação de URLs no backend: apenas http/https públicos, sem credenciais embutidas.
- Instalação dos motores pelo próprio app (Sobre e aviso da Visão geral): download das fontes publicadas, verificação SHA-256 antes de instalar, substituição atômica em `<dados>/engines` e progresso em tempo real. Fontes: yt-dlp e Deno (GitHub Releases oficiais), FFmpeg/FFprobe (BtbN no Windows, Martin Riedl no macOS/Linux).
- Deno passa a ser exigido para liberar downloads (o yt-dlp precisa dele para o YouTube).
- CI no GitHub Actions para Linux, Windows, macOS Intel e Apple Silicon.
