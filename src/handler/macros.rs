#[macro_export]
macro_rules! define_endpoint {
    ($name:ident, $method:ident, $path:expr, $req:ty, $res:ty) => {
        pub struct $name;
        #[async_trait::async_trait]
        impl $crate::handler::traits::ApiEndpoint for $name {
            type Request = $req;
            type Response = $res;
            fn method(&self) -> reqwest::Method {
                reqwest::Method::$method
            }
            fn path(&self) -> String {
                $path.to_string()
            }
            fn body(&self) -> Option<&Self::Request> {
                None
            }
        }
    };
    ($name:ident, $method:ident, $path:expr, $req:ty, $res:ty, body) => {
        pub struct $name {
            pub body: Option<$req>,
        }
        #[async_trait::async_trait]
        impl $crate::handler::traits::ApiEndpoint for $name {
            type Request = $req;
            type Response = $res;
            fn method(&self) -> reqwest::Method {
                reqwest::Method::$method
            }
            fn path(&self) -> String {
                $path.to_string()
            }
            fn body(&self) -> Option<&Self::Request> {
                self.body.as_ref()
            }
        }
    };
}

#[macro_export]
macro_rules! api_endpoint_fn {
    ($fn_name:ident, $endpoint:ident, () -> $res:ty) => {
        pub async fn $fn_name(
            client: &$crate::handler::client,
        ) -> $crate::handler::error::Result<$res> {
            client.execute_trait(&$endpoint).await
        }
    };
    ($fn_name:ident, $endpoint:ident, ($body:expr) -> $res:ty) => {
        pub async fn $fn_name(
            client: &$crate::handler::client,
            body: $crate::paste!(),
        ) -> $crate::handler::error::Result<$res> {
            client.execute_trait(&$endpoint { body: Some(body) }).await
        }
    };
}
