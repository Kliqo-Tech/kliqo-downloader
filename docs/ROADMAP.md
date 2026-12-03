# Roadmap

| Sprint | Tema | Versão | Status |
| --- | --- | --- | --- |
| 01 | Fundação do projeto | v0.1.0 | Em andamento |
| 02 | Motores de processamento | v0.1.0 | — |
| 03 | Downloads individuais | v0.5.0 | — |
| 04 | Playlists e gerenciamento | v0.9.0 | — |
| 05 | Histórico e configurações | v0.9.0 | — |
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
- [ ] Script `setup-binaries.ts` (download + checksum por arquitetura)
- [ ] Sidecars multiplataforma (`externalBin`)
- [x] Instalação dos motores pelo app com verificação SHA-256 (antecipado)
- [ ] Integrar Deno + yt-dlp-ejs
- [x] Consulta de metadados (`yt-dlp -J`)
- [x] Eventos de progresso dos downloads individuais (Tauri events)
