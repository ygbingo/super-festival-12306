use crate::network::http_client::HttpClient;
use log::{debug, info};

pub struct TicketBook {
    http_client: HttpClient,
}

impl TicketBook {
    pub fn new(http_client: HttpClient) -> Self {
        Self {
            http_client,
        }
    }
    
    pub async fn book_ticket(
        &self,
        train_number: &str,
        from_station: &str,
        to_station: &str,
        date: &str,
        seat_type: &str
    ) -> Result<bool, Box<dyn std::error::Error>> {
        info!("开始订票: 车次: {} 日期: {} 座位类型: {}", train_number, date, seat_type);
        
        // 1. 构建订票请求URL
        let book_url = "https://www.12306.cn/otn/leftTicket/submitOrderRequest";
        
        // 2. 准备订票参数
        let form_data = &[
            ("secretStr".to_string(), "".to_string()),  // 需要从余票查询结果中获取
            ("train_date".to_string(), date.to_string()),
            ("back_train_date".to_string(), date.to_string()),
            ("tour_flag".to_string(), "dc".to_string()),
            ("purpose_codes".to_string(), "ADULT".to_string()),
            ("query_from_station_name".to_string(), from_station.to_string()),
            ("query_to_station_name".to_string(), to_station.to_string()),
            ("undefined".to_string(), "".to_string()),
        ];
        
        // 3. 发送订票请求
        let response = self.http_client.post_form(book_url, form_data).await?;
        debug!("订票请求响应状态码: {}", response.status());
        
        // 4. 解析响应内容
        let response_text = response.text().await?;
        debug!("订票请求响应内容: {}", response_text);
        
        // 5. 检查订票是否成功
        if response_text.contains("提交订单成功") {
            info!("订票成功");
            Ok(true)
        } else {
            info!("订票失败");
            Ok(false)
        }
    }
    
    pub async fn confirm_order(&self) -> Result<bool, Box<dyn std::error::Error>> {
        info!("确认订单");
        
        // 1. 构建确认订单URL
        let confirm_url = "https://www.12306.cn/otn/confirmPassenger/confirmOrder";
        
        // 2. 准备确认参数
        let form_data = &[
            ("passengerTicketStr".to_string(), "".to_string()),  // 需要填写乘客信息
            ("oldPassengerStr".to_string(), "".to_string()),
            ("tour_flag".to_string(), "dc".to_string()),
            ("randCode".to_string(), "".to_string()),  // 需要验证码
            ("purpose_codes".to_string(), "ADULT".to_string()),
            ("key_check_isChange".to_string(), "N".to_string()),
            ("leftTicketStr".to_string(), "".to_string()),
            ("seat_detail_ids".to_string(), "".to_string()),
            ("train_location".to_string(), "".to_string()),
            ("choose_seats".to_string(), "".to_string()),
            ("dwAll".to_string(), "N".to_string()),
        ];
        
        // 3. 发送确认请求
        let response = self.http_client.post_form(confirm_url, form_data).await?;
        debug!("确认订单响应状态码: {}", response.status());
        
        // 4. 解析响应内容
        let response_text = response.text().await?;
        debug!("确认订单响应内容: {}", response_text);
        
        // 5. 检查确认是否成功
        if response_text.contains("确认成功") {
            info!("订单确认成功");
            Ok(true)
        } else {
            info!("订单确认失败");
            Ok(false)
        }
    }
}
