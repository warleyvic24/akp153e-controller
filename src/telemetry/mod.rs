//! Observabilidade: logs estruturados (`tracing`), saúde (`/health`) e threads com nome.
//!
//! Camada de baixo: não usa editor, serviço nem CLI (só a pasta da config, para achar o log).
pub mod health;
mod logging;

pub use logging::{init, Mode};

use std::thread::JoinHandle;

/// Cria uma thread com nome (aparece no `top -H`, no gdb e no campo `threadName` do log).
/// `None` se o sistema recusar a thread; a falha vai para o log.
pub fn spawn_named<F, T>(name: &str, f: F) -> Option<JoinHandle<T>>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    std::thread::Builder::new()
        .name(name.to_string())
        .spawn(f)
        .inspect_err(
            |e| tracing::error!(thread = name, error = %e, "não foi possível criar a thread"),
        )
        .ok()
}

/// Thread de vida longa com nome, registrada na saúde: `/health` mostra se ela ainda está de pé
/// e, se ela chama [`health::beat`], há quanto tempo deu sinal.
pub fn spawn_tracked<F>(name: &'static str, f: F)
where
    F: FnOnce() + Send + 'static,
{
    spawn_named(name, move || {
        let _alive = health::register(name);
        f();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn named_threads_carry_their_name() {
        let h = spawn_named("kf-test-name", || {
            std::thread::current().name().map(str::to_string)
        })
        .expect("thread");
        assert_eq!(h.join().unwrap().as_deref(), Some("kf-test-name"));
    }
}
