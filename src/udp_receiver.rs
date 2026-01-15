use std::{
    io,
    net::{SocketAddr, UdpSocket},
};

use socket2::{Domain, Protocol, Socket, Type};

use crate::{clock::Clock, packet::VideoPacketHeader};

#[derive(Clone)]
pub struct ReceivedPacket {
    pub header: VideoPacketHeader,
    pub payload: Vec<u8>,
    pub arrival_time_ms: u64,
}

pub struct UdpReceiver {
    socket: UdpSocket,
    recv_buffer: Vec<u8>,
    clock: Clock,
}

impl UdpReceiver {
    pub fn new(bind_addr: SocketAddr) -> io::Result<Self> {
        let domain = if bind_addr.is_ipv4() {
            Domain::IPV4
        } else {
            Domain::IPV6
        };

        let socket = Socket::new(domain, Type::DGRAM, Some(Protocol::UDP))?;
        socket.set_nonblocking(true)?;
        socket.set_recv_buffer_size(4 * 1024 * 1024)?;
        socket.bind(&bind_addr.into())?;
        let udp_socket: UdpSocket = socket.into();

        Ok(Self {
            socket: udp_socket,
            recv_buffer: vec![0u8; 2048],
            clock: Clock::new(),
        })
    }

    pub fn receive(&mut self) -> io::Result<Vec<ReceivedPacket>> {
        let mut packets = Vec::new();

        loop {
            match self.socket.recv_from(&mut self.recv_buffer) {
                Ok((size, _src)) => {
                    if size < VideoPacketHeader::SIZE as usize {
                        continue;
                    }
                    let arrival_time_ms = self.clock.now_ms();
                    let header = VideoPacketHeader::deserialize(
                        &self.recv_buffer[..VideoPacketHeader::SIZE as usize],
                    );

                    let payload_start = VideoPacketHeader::SIZE as usize;
                    let payload_end = payload_start + header.payload_len as usize;

                    if payload_end > size {
                        continue;
                    }

                    let payload = self.recv_buffer[payload_start..payload_end].to_vec();
                    packets.push(ReceivedPacket {
                        header,
                        payload,
                        arrival_time_ms,
                    });
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    break;
                }
                Err(e) => return Err(e),
            }
        }
        Ok(packets)
    }
}
