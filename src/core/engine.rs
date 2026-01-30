use crate::config::settings::Config;
use crate::login::auth::AuthManager;
use crate::network::http_client::HttpClient;
use crate::ticket::book::TicketBook;
use crate::ticket::query::TicketQuery;
use log::{info, error};

pub struct TicketEngine {
    config: Config,
    #[allow(dead_code)]
    http_client: HttpClient,
    auth_manager: AuthManager,
    ticket_query: TicketQuery,
    ticket_book: TicketBook,
}

impl TicketEngine {
    pub fn new(config: Config, http_client: HttpClient) -> Self {
        let auth_manager = AuthManager::new(http_client.clone());
        let ticket_query = TicketQuery::new(http_client.clone());
        let ticket_book = TicketBook::new(http_client.clone());
        
        Self {
            config,
            http_client,
            auth_manager,
            ticket_query,
            ticket_book,
        }
    }
    
    pub async fn run(&self) -> Result<(), Box<dyn std::error::Error>> {
        info!("抢票引擎启动");
        
        // 1. 登录12306网站
        let login_result = self.auth_manager.login(
            &self.config.user.username,
            &self.config.user.password
        ).await?;
        
        if !login_result {
            error!("登录失败，抢票流程终止");
            return Ok(());
        }
        
        // 2. 检查登录状态
        let login_status = self.auth_manager.check_login_status().await?;
        if !login_status {
            error!("登录状态检查失败，抢票流程终止");
            return Ok(());
        }
        
        // 3. 开始轮询余票
        info!("开始轮询余票");
        let ticket_info = self.ticket_query.poll_remaining_tickets(
            &self.config.ticket.from_station,
            &self.config.ticket.to_station,
            &self.config.ticket.date,
            &self.config.ticket.train_number,
            self.config.settings.poll_interval
        ).await?;
        
        if ticket_info.is_none() {
            error!("未查询到余票，抢票流程终止");
            return Ok(());
        }
        
        // 4. 发现余票，开始订票
        info!("发现余票，开始订票");
        let book_result = self.ticket_book.book_ticket(
            &self.config.ticket.train_number,
            &self.config.ticket.from_station,
            &self.config.ticket.to_station,
            &self.config.ticket.date,
            &self.config.ticket.seat_type
        ).await?;
        
        if !book_result {
            error!("订票失败，抢票流程终止");
            return Ok(());
        }
        
        // 5. 确认订单
        info!("订票成功，开始确认订单");
        let confirm_result = self.ticket_book.confirm_order().await?;
        
        if !confirm_result {
            error!("订单确认失败，抢票流程终止");
            return Ok(());
        }
        
        // 6. 抢票成功
        info!("抢票成功！请及时支付");
        Ok(())
    }
}
