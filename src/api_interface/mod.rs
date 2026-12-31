pub mod api;
pub mod request;
mod respond;

use actix_web::web::ServiceConfig;

/// The single registration point for every route exposed by the API layer.
///
/// Add new route handlers to this list; `configure` is mounted by `main.rs`.
macro_rules! register_api_routes {
    ($($handler:path),+ $(,)?) => {
        pub fn configure(cfg: &mut ServiceConfig) {
            $(
                cfg.service($handler);
            )+
        }

        #[cfg(test)]
        const REGISTERED_HANDLER_NAMES: &[&str] = &[$(stringify!($handler)),+];
    };
}

register_api_routes!(api::get_blocklist_qq_user_id, api::post_blacklist_user, api::todo);

#[cfg(test)]
mod tests {
    use super::REGISTERED_HANDLER_NAMES;

    const ROUTE_ATTRIBUTE_PREFIXES: [&str; 8] = [
        "#[get(",
        "#[post(",
        "#[put(",
        "#[delete(",
        "#[patch(",
        "#[head(",
        "#[options(",
        "#[route(",
    ];

    fn function_name(path: &str) -> &str {
        path.rsplit(|character: char| !(character.is_ascii_alphanumeric() || character == '_'))
            .next()
            .unwrap_or(path)
    }

    /// Collect handler names declared with an Actix route attribute.
    fn route_handlers(source: &str) -> Vec<&str> {
        let mut handlers = Vec::new();
        let mut pending_route = false;

        for line in source.lines() {
            let line = line.trim();

            if ROUTE_ATTRIBUTE_PREFIXES
                .iter()
                .any(|prefix| line.starts_with(prefix))
            {
                pending_route = true;
                continue;
            }

            if !pending_route {
                continue;
            }

            if let Some(position) = line.find("fn ") {
                let rest = &line[position + 3..];
                let name = rest
                    .split(|character: char| {
                        !(character.is_ascii_alphanumeric() || character == '_')
                    })
                    .next()
                    .unwrap_or_default();

                if !name.is_empty() {
                    handlers.push(name);
                    pending_route = false;
                }
            }
        }

        handlers
    }

    #[test]
    fn every_route_handler_is_registered() {
        let handlers = route_handlers(include_str!("api.rs"));
        assert!(!handlers.is_empty(), "未在 api.rs 中找到任何路由处理函数");

        let missing: Vec<&str> = handlers
            .iter()
            .copied()
            .filter(|handler| {
                !REGISTERED_HANDLER_NAMES
                    .iter()
                    .any(|registered| function_name(registered) == *handler)
            })
            .collect();

        assert!(
            missing.is_empty(),
            "以下路由处理函数尚未在 api_interface::configure / register_api_routes! 中注册: {missing:?}"
        );
    }
}
