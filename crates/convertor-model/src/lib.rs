//! [`plan::Plan`] 声明编排意图，[`profile::Profile`] 承载 Convertor 内部流转的策略数据，
//! [`client_profile::ClientProfile`] 表达客户端原生文档。

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod client;
pub mod client_profile;
pub mod general;
pub mod http_url;
pub mod plan;
pub mod profile;
