use crate::parser;
use parser::parameters::{Parameters, TypeScan};
use std::os::raw::c_int;
use std::net::{IpAddr, Ipv4Addr};

const SOCK_RAW: c_int = 3;
const IPPROTO_TCP: c_int = 6;

unsafe extern "C" {
    fn create_socket() -> c_int;
	fn send_packet(fd: c_int, packet: *const u8, len: c_int, dst_ip: u32) -> c_int;
}


pub struct Engine {
	parameter: Parameters,
	src_ip: Ipv4Addr,
	src_port: u16,
	socket_fd: i32
}

impl Engine {
	pub fn new(param: Parameters, ip: Ipv4Addr) -> Self {
		let port: u16 = 9874;
		let socket_fd = unsafe {
			create_socket()
		};
		if socket_fd < 0 {
			eprintln!("failed to create socket {ip}:{port}");
			std::process::exit(1);

		}
		return Engine { 
			parameter: param,
			src_ip: ip,
			src_port : port,
			socket_fd
		};
	}

	fn create_ip_header(&self, dst_ip: [u8; 4]) ->[u8; 20] {
		let mut header: [u8; 20] = [0; 20];

		header[0] = (4 << 4) | 5;
		header[1] = 0;
		header[2..4].copy_from_slice(&40u16.to_be_bytes());
		header[4..6].copy_from_slice(&0u16.to_be_bytes());
		header[6..8].copy_from_slice(&0u16.to_be_bytes());
		header[8] = 64;
		header[9] = 6;
		header[10..12].copy_from_slice(&0u16.to_be_bytes());
		header[12..16].copy_from_slice(&self.src_ip.octets());
		header[16..20].copy_from_slice(&dst_ip);
		header
	}

	fn create_tcp_header(&self, dst_port: u16, seq: u32, scan: &TypeScan) -> [u8; 20] { 
		
		let mut header: [u8; 20] = [0; 20];
		let window: u16 = 1024;

		let flags: u8 = match scan {
			TypeScan::NULL => 0x00,
			TypeScan::UDP  => 0x00,
			TypeScan::XMAS => 0x01 | 0x08 | 0x20,
			TypeScan::SYN  => 0x02,
			TypeScan::ACK  => 0x10,
		};

		header[0..2].copy_from_slice(&self.src_port.to_be_bytes());
		header[2..4].copy_from_slice(&dst_port.to_be_bytes());
		header[4..8].copy_from_slice(&seq.to_be_bytes());
		header[8..12].copy_from_slice(&0u32.to_be_bytes());
		header[12] = 5 << 4;
		header[13] = flags;
		header[14..16].copy_from_slice(&window.to_be_bytes());
		header
	}

	fn  create_tcp_checksum(&self, dst_ip: [u8; 4], tcp: &[u8]) -> u16 {
		
		let src = self.src_ip.octets();
		let mut sum: u32 = 0;
		sum += u16::from_be_bytes([src[0], src[1]]) as u32;
		sum += u16::from_be_bytes([src[2], src[3]]) as u32;
		sum += u16::from_be_bytes([dst_ip[0], dst_ip[1]]) as u32;
		sum += u16::from_be_bytes([dst_ip[2], dst_ip[3]]) as u32;
		sum += 6u32;
		sum += tcp.len() as u32;

		let mut i = 0;
		while i + 1 < tcp.len() {
			sum += u16::from_be_bytes([tcp[i], tcp[i + 1]]) as u32;
			i += 2;
		}

		if tcp.len() % 2 == 1 {
			sum += u16::from_be_bytes([tcp[tcp.len() - 1], 0]) as u32;
		}

		while (sum >> 16) != 0 {
			sum = (sum & 0xffff) + (sum >> 16);
		}

		!(sum as u16)
	}

	pub fn run(&self) {
		
		//⚠️  nmap le randomise pour la furtivité (éviter qu'on prédise ses sondes) et pour encoder du matching
		let seq: u32 = 0;

		for ip in &self.parameter.ip {
			for port in &self.parameter.ports {
				for scan_type in &self.parameter.scan {
					let ip_header = self.create_ip_header(ip.octets());
					let mut tcp = self.create_tcp_header(*port, seq, scan_type);
					let cksum= self.create_tcp_checksum(ip.octets(), &tcp);
					tcp[16..18].copy_from_slice(&cksum.to_be_bytes());

					let mut header = [0u8;40];
					header[0..20].copy_from_slice(&ip_header);
					header[20..40].copy_from_slice(&tcp);

					let dst_ip = u32::from_ne_bytes(ip.octets());
					let sent = unsafe {
						send_packet(self.socket_fd, header.as_ptr(), 40, dst_ip)
					};
					if sent < 0 {
						eprintln!("échec d'envoi vers {ip}:{port}");
					}
					println!("packet envoye")
				}

			}
		}
	}
}