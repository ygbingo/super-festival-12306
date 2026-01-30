use crate::network::http_client::HttpClient;
use log::{debug, info};

pub struct TicketQuery {
    http_client: HttpClient,
}

impl TicketQuery {
    pub fn new(http_client: HttpClient) -> Self {
        Self {
            http_client,
        }
    }
    
    pub async fn query_remaining_tickets(
        &self,
        from_station: &str,
        to_station: &str,
        date: &str,
        train_number: &str
    ) -> Result<Option<String>, Box<dyn std::error::Error>> {
        info!("查询余票: {} -> {} 日期: {} 车次: {}", from_station, to_station, date, train_number);
        
        // 1. 构建余票查询URL
        let query_url = format!(
            "https://www.12306.cn/otn/leftTicket/query?leftTicketDTO.train_date={}&leftTicketDTO.from_station={}&leftTicketDTO.to_station={}&purpose_codes=ADULT",
            date, from_station, to_station
        );
        
        // 2. 发送查询请求
        let response = self.http_client.get(&query_url).await?;
        debug!("余票查询响应状态码: {}", response.status());
        
        // 3. 解析响应内容
        let response_text = response.text().await?;
        debug!("余票查询响应内容: {}", response_text);
        
        // 4. 提取余票信息
        // 注意：实际解析需要根据12306的响应格式进行调整
        // 这里只是一个示例，实际实现需要更复杂的解析逻辑
        
        // 5. 检查是否有票
        if response_text.contains(train_number) && response_text.contains("有") {
            info!("发现余票");
            Ok(Some(response_text))
        } else {
            info!("暂无余票");
            Ok(None)
        }
    }
    
    pub async fn poll_remaining_tickets(
        &self,
        from_station: &str,
        to_station: &str,
        date: &str,
        train_number: &str,
        interval: u64
    ) -> Result<Option<String>, Box<dyn std::error::Error>> {
        loop {
            let result = self.query_remaining_tickets(from_station, to_station, date, train_number).await?;
            if result.is_some() {
                return Ok(result);
            }
            
            // 等待指定时间后再次查询
            tokio::time::sleep(tokio::time::Duration::from_millis(interval)).await;
        }
    }
}
