use crate::network::http_client::HttpClient;
use log::{debug, info};
use base64;

pub struct AuthManager {
    http_client: HttpClient,
}

impl AuthManager {
    pub fn new(http_client: HttpClient) -> Self {
        Self {
            http_client,
        }
    }
    
    pub async fn login(&self, username: &str, _password: &str) -> Result<bool, Box<dyn std::error::Error>> {
        info!("开始登录12306网站");
        debug!("登录用户名: {}", username);
        
        // 1. 访问登录页面获取必要的cookie和参数
        let login_page_url = "https://www.12306.cn/otn/resources/login.html";
        let response = self.http_client.get(login_page_url).await?;
        debug!("登录页面响应状态码: {}", response.status());
        
        // 2. 获取二维码
        let qr_code_url = "https://www.12306.cn/passport/web/create-qr64";
        let form_data = &[
            ("appid".to_string(), "otn".to_string()),
        ];
        let qr_response = self.http_client.post_form(qr_code_url, form_data).await?;
        debug!("二维码请求响应状态码: {}", qr_response.status());
        
        // 解析二维码响应
        let qr_data: serde_json::Value = qr_response.json().await?;
        debug!("二维码响应数据: {:?}", qr_data);
        
        // 获取uuid和二维码图片
        let uuid = qr_data["uuid"].as_str().unwrap_or("");
        let result_code = qr_data["result_code"].as_str().unwrap_or("");
        let result_message = qr_data["result_message"].as_str().unwrap_or("");
        
        if result_code != "0" {
            info!("生成二维码失败: {}", result_message);
            return Ok(false);
        }
        
        // 保存二维码图片到本地
        if let Some(image_data) = qr_data["image"].as_str() {
            if let Ok(image_bytes) = base64::decode(image_data) {
                std::fs::write("qrcode.png", image_bytes)?;
                info!("二维码图片已保存到 qrcode.png，请使用12306 APP扫描");
                
                // 自动打开二维码图片
                info!("正在打开二维码图片...");
                let open_result = std::process::Command::new("cmd.exe")
                    .args(&["/c", "start", "qrcode.png"])
                    .status()?;
                if open_result.success() {
                    info!("二维码图片已成功打开");
                } else {
                    info!("打开二维码图片失败，请手动打开 qrcode.png 文件");
                }
            }
        }
        
        info!("请使用12306 APP扫描二维码登录");
        info!("登录完成后，脚本将自动检测登录状态...");
        
        // 3. 轮询检查二维码登录状态
        let check_interval = std::time::Duration::from_secs(2);
        let max_checks = 60; // 最多检查60次，约2分钟
        
        for i in 0..max_checks {
            // 检查二维码登录状态
            let check_url = "https://www.12306.cn/passport/web/checkqr";
            let form_data = &[
                ("uuid".to_string(), uuid.to_string()),
                ("appid".to_string(), "otn".to_string()),
            ];
            
            let check_response = self.http_client.post_form(check_url, form_data).await?;
            let check_data: serde_json::Value = check_response.json().await?;
            debug!("二维码登录状态检查响应: {:?}", check_data);
            
            // 解析登录状态
            let result_code = check_data["result_code"].as_str().unwrap_or("");
            let result_message = check_data["result_message"].as_str().unwrap_or("");
            
            debug!("二维码登录状态检查响应: 结果码: {}, 消息: {}", result_code, result_message);
            
            match result_code {
                "0" => {
                    // 检查是否包含"登录成功"或"已登录"等关键字
                    if result_message.contains("登录成功") || result_message.contains("已登录") {
                        info!("登录成功: {}", result_message);
                        // 4. 检查登录状态
                        let login_status = self.check_login_status().await?;
                        if login_status {
                            info!("登录状态验证成功");
                            return Ok(true);
                        } else {
                            info!("登录状态验证失败");
                            return Ok(false);
                        }
                    } else {
                        // 二维码状态查询成功，但可能还未登录
                        debug!("二维码状态查询成功，但可能还未登录: {}", result_message);
                    }
                }
                "1" => {
                    info!("二维码已扫描，等待用户确认...");
                }
                "2" => {
                    info!("二维码已过期，请重新获取");
                    return Ok(false);
                }
                "3" => {
                    info!("二维码验证失败，请重新扫描");
                    return Ok(false);
                }
                _ => {
                    debug!("登录状态检查中，结果码: {}, 消息: {}", result_code, result_message);
                }
            }
            
            // 等待一段时间后再次检查
            tokio::time::sleep(check_interval).await;
        }
        
        info!("登录超时，请重新尝试");
        Ok(false)
    }
    
    pub async fn check_login_status(&self) -> Result<bool, Box<dyn std::error::Error>> {
        // 检查登录状态
        let check_url = "https://www.12306.cn/otn/login/checkUser";
        let response = self.http_client.get(check_url).await?;
        
        let response_text = response.text().await?;
        debug!("登录状态检查响应: {}", response_text);
        
        if response_text.contains("用户已登录") || response_text.contains("true") {
            Ok(true)
        } else {
            Ok(false)
        }
    }
}
