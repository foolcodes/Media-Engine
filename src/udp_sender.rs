use socket2::{Domain, Protocol, Socket, Type};
use std::io::{self, ErrorKind};
use std::net::{SocketAddr, UdpSocket};

use crate::packet::VideoPacketHeader;
use crate::packetizer::VideoPacket;

pub struct UdpSender {
    socket: UdpSocket,
    remote_addr: SocketAddr,
}

impl UdpSender {
    pub fn new(bind_addr: SocketAddr, remote_addr: SocketAddr) -> io::Result<Self> {
        let domain = if bind_addr.is_ipv4() {
            Domain::IPV4
        } else {
            Domain::IPV6
        };
        let socket = Socket::new(domain, Type::DGRAM, Some(Protocol::UDP))?;
        socket.set_send_buffer_size(4 * 1024 * 1024)?;
        socket.set_nonblocking(true)?; // setting this to true because media threads are never blocked. if the kernel buffer is full its better to drop the packets instead of blocking which will introduce latency
        socket.bind(&bind_addr.into())?;
        let udp_socket: UdpSocket = socket.into();

        Ok(Self {
            socket: udp_socket,
            remote_addr,
        })
    }

    pub fn send_packet(&self, packet: &VideoPacket) -> io::Result<()> {
        let video_header_size = VideoPacketHeader::SIZE as usize;
        let mut buffer = Vec::with_capacity(video_header_size + packet.payload.len());
        buffer.resize(VideoPacketHeader::SIZE as usize, 0);
        packet.header.serialize(&mut buffer[..video_header_size]);
        buffer.extend_from_slice(&packet.payload);

        match self.socket.send_to(&buffer, self.remote_addr) {
            Ok(_) => Ok(()),
            Err(e) if e.kind() == ErrorKind::WouldBlock => Ok(()), // droping the packet instead of blocking
            Err(e) => Err(e),
        }
    }
}
