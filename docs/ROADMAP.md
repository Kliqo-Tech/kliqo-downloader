# Roadmap

| Sprint | Tema | Versão | Status |
| --- | --- | --- | --- |
| 01 | Fundação do projeto | v0.1.0 | Implementada |
| 02 | Motores de processamento | v0.1.0 | Implementada, validação por plataforma pendente |
| 03 | Downloads individuais | v0.5.0 | Implementada |
| 04 | Playlists e gerenciamento | v0.9.0 | Implementada, validação de interface pendente |
| 05 | Histórico e configurações | v0.9.0 | Implementada, validação de interface pendente |
| 06 | Recursos avançados | v1.1.0 | — |
| 07 | Conversor multimídia | v2.0.0 | — |
| 08 | Distribuição e qualidade | v2.0.0 | — |

## Sprint 01 — Fundação
- [x] Criar repositório Git
- [x] Configurar Tauri 2 + Vue 3 + TypeScript
- [x] Configurar Tailwind e shadcn-vue
- [x] Definir arquitetura Rust
- [x] Configurar Pinia e Vue Router
- [x] Implementar layout principal e temas
- [x] Configurar SQLite e migrations

Extras antecipados: i18n (pt/en/es), detecção de motores, validação de URL, CI multiplataforma.

## Sprint 02 — Motores
- [x] Preparador de sidecars com verificação SHA-256 (`npm run engines:prepare`)
- [x] Perfil opcional de build com sidecars (`externalBin`)
- [x] Instalação dos motores pelo app com verificação SHA-256 (antecipado)
- [x] Integrar Deno com o EJS incluído no executável oficial do yt-dlp
- [x] Consulta de metadados (`yt-dlp -J`)
- [x] Eventos de progresso dos downloads individuais (Tauri events)

## Sprint 03 — Downloads individuais

- [x] Downloads MP4 e MP3 com seleção de resolução e qualidade
- [x] Pasta padrão ou seleção de destino por download
- [x] Cancelamento de itens na fila e durante o processamento
- [x] Tratamento de falhas e prévia de metadados

## Sprint 04 — Playlists e gerenciamento

- [x] Consulta de playlists e seleção individual de vídeos
- [x] Subpasta automática por playlist
- [x] Fila persistente e limite de downloads simultâneos
- [x] Recuperação de itens interrompidos e reaproveitamento de arquivos parciais compatíveis
- [x] Notificações nativas controladas pelas preferências

A consulta mostra até 200 entradas. A retomada depende do suporte do servidor e do motor ao arquivo parcial.

## Sprint 05 — Histórico e configurações

- [x] Histórico SQLite, dashboard e central de configurações
- [x] Busca em Downloads e no Histórico, com filtro por status no Histórico
- [x] Prevenção de duplicidade por URL, formato e qualidade
- [x] Logs diários de operações, sem URLs, cookies ou credenciais
- [x] Detecção de links no clipboard com opção explícita

A verificação de plataformas e os testes de interface fazem parte da Sprint 08.
