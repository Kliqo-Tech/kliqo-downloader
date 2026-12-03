# Instruções para agentes de desenvolvimento

Leia `docs/ARCHITECTURE.md` antes de alterar o código.

## Regras obrigatórias
- Não usar Electron, backend remoto, cadastro ou autenticação.
- Não usar APIs de download de terceiros como dependência principal.
- Nada de funcionalidade simulada ou dados mockados fora de testes. Sem backend, mostre estado vazio — nunca dados inventados.
- O frontend nunca executa comandos do sistema: tudo passa por comandos Tauri em `src-tauri/src/commands`.
- Processos externos só via `infrastructure::process` (`Command` com argumentos separados). Nunca concatenar entrada do usuário em linha de comando nem usar shell.
- Nada bloqueante na thread da interface: use `async` + `spawn_blocking` para processos e I/O pesado.
- A camada `domain` não depende de Tauri, SQLite ou executáveis externos.
- Não sobrescrever arquivos do usuário sem autorização. Excluir histórico não apaga o arquivo físico.
- Não registrar tokens, cookies ou credenciais em logs.
- Não contornar DRM ou controles de acesso.
- Novas permissões Tauri: mínimas, em `src-tauri/capabilities`.
- Nova migration = novo arquivo `NNNN_nome.sql` + entrada em `infrastructure/database/migrations.rs`. Nunca editar uma migration publicada.
- Textos de interface só em `src/locales/*.json` (pt-BR, en, es com as mesmas chaves).
- Registrar alterações relevantes no `CHANGELOG.md`.

## Verificação
```bash
npm run typecheck && npx vite build
cd src-tauri && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```
