# Arquitetura

```
Vue 3 (src/)  ──invoke/events──▶  Tauri IPC  ──▶  Rust (src-tauri/src/)
                                                  commands/      ponte IPC, finos
                                                  services/      casos de uso
                                                  domain/        regras puras, testáveis
                                                  repositories/  SQL
                                                  infrastructure/
                                                    database/    SQLite + migrations
                                                    engines.rs   localização dos motores
                                                    process.rs   execução segura de processos
```

## Frontend (`src/`)
- `services/ipc.ts` — único ponto de chamada ao backend, tipado. Fora do Tauri lança `IpcError("unavailable")`, e as stores mostram estado vazio.
- `stores/` — Pinia: `app` (info, motores, indicadores), `settings` (persistidas no SQLite), `ui` (preferências locais).
- `components/ui/` — componentes no padrão shadcn-vue sobre reka-ui. `components.json` permite adicionar outros pelo CLI.
- `locales/` — traduções separadas do código.

## Backend (`src-tauri/src/`)
- **Erros**: `AppError` serializa como `{ code, message }`.
- **Progresso de downloads**: o yt-dlp fornece o percentual da transferência atual e sinaliza o pós-processamento. O evento `download-progress` identifica o download no frontend. O SQLite guarda o status e o resultado, enquanto o progresso em tempo real fica em memória.
- **Banco**: `kliqo.db` no diretório de dados do app; WAL, `foreign_keys = ON`. Mídia nunca é guardada no banco.
- **Configurações**: só chaves de `domain::settings::SettingKey` são aceitas, cada uma com validação.
- **Instalação de motores** (`infrastructure/engines/installer.rs`): baixa das fontes publicadas, calcula o SHA-256 durante o download, compara com o checksum da fonte, extrai e renomeia atomicamente em `<dados>/engines`. Progresso pelo evento `engine-install-progress`. Teste real de rede: `cargo test -- --ignored installs_from_network`.
- **Motores**: buscados em `<dados>/engines` (atualizáveis, fora do pacote assinado), depois ao lado do executável (sidecars) e, só em debug, no `PATH`.

## Segurança
- Permissões Tauri mínimas (`capabilities/default.json`).
- URLs validadas no backend (`domain::url`): http/https, sem hosts locais/privados, sem credenciais, sem caracteres de controle.
- Processos sem shell, com argumentos separados.
