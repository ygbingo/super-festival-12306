use crate::config::settings::Config;
use crate::core::engine::TicketEngine;
use crate::network::http_client::HttpClient;
use crate::utils::logger::init_logger;
use log::{info, error};

mod config;
mod core;
mod login;
mod network;
mod ticket;
mod utils;

#[tokio::main]
async fn main() {
    // 初始化日志系统
    init_logger();
    info!("12306 Rust抢票脚本启动");
    
    // 加载配置文件
    let config = match Config::load("config.toml") {
        Ok(config) => config,
        Err(e) => {
            error!("加载配置文件失败: {}", e);
            return;
        }
    };
    
    // 创建HTTP客户端
    let http_client = match HttpClient::new() {
        Ok(client) => client,
        Err(e) => {
            error!("创建HTTP客户端失败: {}", e);
            return;
        }
    };
    
    // 初始化抢票引擎
    let engine = TicketEngine::new(config, http_client);
    
    // 运行抢票流程
    if let Err(e) = engine.run().await {
        error!("抢票流程执行失败: {}", e);
    }
    
    info!("12306 Rust抢票脚本结束");
}
