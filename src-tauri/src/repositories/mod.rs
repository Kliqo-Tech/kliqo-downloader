//! Acesso a dados. Cada repositório recebe a conexão já bloqueada, para que os
//! serviços controlem transações e o tempo de lock.

pub mod downloads;
pub mod engine_versions;
pub mod settings;
