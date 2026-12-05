use defmt::info;
use embassy_net::Stack;
use leasehund::DhcpServer;

use super::{
    AP_DNS_SERVER_STR, AP_GATEWAY_STR, AP_IP_STR, AP_SUBNET_MASK_STR, DHCP_CLIENT_IP_STR,
    DHCP_POOL_END_STR, parse_ipv4,
};

#[embassy_executor::task]
pub(super) async fn server_task(stack: Stack<'static>) {
    let ap_ip = parse_ipv4(AP_IP_STR);
    let ap_subnet_mask = parse_ipv4(AP_SUBNET_MASK_STR);
    let ap_gateway = parse_ipv4(AP_GATEWAY_STR);
    let ap_dns_server = parse_ipv4(AP_DNS_SERVER_STR);
    let dhcp_client_ip = parse_ipv4(DHCP_CLIENT_IP_STR);
    let dhcp_pool_end = parse_ipv4(DHCP_POOL_END_STR);
    let mut server = DhcpServer::<2, 1>::new(
        ap_ip,
        ap_subnet_mask,
        ap_gateway,
        ap_dns_server,
        dhcp_client_ip,
        dhcp_pool_end,
    );
    let Err(error) = server.run(stack).await;
    info!("DHCP server error: {:?}", error);
}
