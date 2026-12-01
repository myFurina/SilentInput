mod codec;
mod session;
mod server;
#[cfg(test)]
mod tests;

#[cfg(test)]
pub use codec::{
    encode_base64, seal_udp_packet, FLAG_FEC_PREV1, FLAG_FEC_PREV2, FLAG_HI_RES_WHEEL,
    FLAG_HWHEEL, GCM_TAG_LEN, HEADER_LEN, PKT_MOUSE_MOVE, PKT_PROBE, PKT_PROBE_ACK,
    PKT_TOUCHPAD, PKT_TOUCH_ACK, UDP_MAGIC,
};
pub use session::UdpSessionRegistry;
#[cfg(test)]
pub use session::{ReplayWindow, DIR_CLIENT_TO_SERVER, DIR_SERVER_TO_CLIENT};
pub use server::run_udp_mouse_server;
#[cfg(test)]
pub use server::handle_udp_packet;
#[cfg(test)]
use codec::decode_udp_packet_action;
#[cfg(test)]
use codec::UdpPacketAction;
#[cfg(test)]
use server::{UdpMoveSmoother, UDP_PACER_INTERVAL};
