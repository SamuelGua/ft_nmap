use std::fs::File;
use std::io;
use std::io::BufRead;
use std::net::{ToSocketAddrs, SocketAddr, Ipv4Addr};
use std::fmt;

pub enum TypeScan { SYN, NULL, ACK, XMAS, UDP }

impl fmt::Display for TypeScan {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let s = match self {
            TypeScan::SYN  => "SYN",
            TypeScan::NULL => "NULL",
            TypeScan::ACK  => "ACK",
            TypeScan::XMAS => "XMAS",
            TypeScan::UDP  => "UDP",
        };
        write!(f, "{s}")
    }
}

pub struct Parameters {
    pub ports: Vec<u16>,
    pub ip: Vec<Ipv4Addr>,
    pub speedup: u16,
    pub scan: Vec<TypeScan>,
}
// [--help] [--ports [Numbers/ranged]] --ip IP_ADDRESS | --file FILE [--speedup] [--scan [type]]
impl Parameters {
    pub fn new_argv<I>(mut args: I) -> Result<Self, String>
    where I: Iterator<Item = String> {
        let mut ports: Vec<u16> = Vec::new();
        let mut ip: Vec<Ipv4Addr> = Vec::new();
        let mut speedup: u16 = 1;
        let mut scan: Vec<TypeScan> = Vec::new();

        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--help" => {
                    Self::print_helper();
                    std::process::exit(0);
                }
                "--ports" => {
                        let value = args.next().ok_or_else(|| "Option --ports attend une liste de ports en paramètre.".to_string())?;
                        let parsed_ports = Self::setup_ports(&value)?;
                        ports.extend(parsed_ports);
                }
                "--ip" => {
                    if ip.is_empty() == false {
                       return Err("--ip is already set".to_string())
                    }
                    let value = args.next().ok_or_else(|| "Option --ip attend une IP".to_string())?;
                    let parsed_ip = Self::setup_ip(&value)?;
                    ip.push(parsed_ip);
                }
                "--file" => {
                    if ip.is_empty() == false {
                        return Err("--ip is already set".to_string())
                    }
                    let value = args.next().ok_or_else(|| "Option --scan attend une de ces valeurs".to_string())?;
                    let parsed_file = Self::setup_ip_in_file(&value)?;
                    ip.extend(parsed_file);
                }
                "--speedup" => {
                    let value = args.next().ok_or_else(|| "Option --speedup attend un argument".to_string())?;
                    let parsed_speedup = Self::setup_speedup(&value)?;
                    if parsed_speedup > 250 {
                        speedup = 250
                    } else {
                        speedup = parsed_speedup;
                    }
                }
                "--scan" => {
                    let value = args.next().ok_or_else(|| "Option --scan attend une de ces valeurs".to_string())?;
                    let parsed_scan = Self::setup_scan(&value)?;
                    scan = parsed_scan;
                }
                _ => {
                    if ip.is_empty() {
                        match Self::resolve_fqdn(&arg) {
                            Ok(ip_fqdn) => {
                                ip.push(ip_fqdn);
                                continue;
                            },
                            Err(e) => return Err(format!("{e}: {arg}")),
                        }
                    }
                    return Err(format!("Incorrect argument: {arg}"))
                }
            }
        }

        if ip.is_empty() {
            return Err("No ip specified".to_string());
        }
        if ports.is_empty() {
            ports.extend(1..=1024)
        } else {
            ports.sort();
            ports.dedup();
        }

        Ok(Parameters { ports, ip, speedup, scan })
    }

    fn setup_scan(scan_arg: &str) -> Result<Vec<TypeScan>, String> {
        scan_arg
            .split(',')
            .map(|scan| match scan.trim() {
                "SYN" => Ok(TypeScan::SYN),
                "NULL" => Ok(TypeScan::NULL),
                "ACK" => Ok(TypeScan::ACK),
                "XMAS" => Ok(TypeScan::XMAS),
                "UDP" => Ok(TypeScan::UDP),
                _ => Err("Wrong parameter format.".to_string()),
            })
            .collect()
    }

    fn setup_ports(args: &str) -> Result<Vec<u16>, String> {
        let mut ports: Vec<u16> = Vec::new();

        let mut parts: Vec<&str> = args.split(',').collect();
        for part in parts.iter_mut() {
            if let Some((start, end)) = part.split_once("-") {

                let min = start.parse::<u16>().map_err(|_| format!("Invalid port number start: {}", start))?;
                let max = end.parse::<u16>().map_err(|_| format!("Invalid port number end: {}", end))?;
                if min > max {
                    return Err(format!("Invalid port number start: {}", start));
                }
                for p in min..=max {
                    ports.push(p);
                }
            } else {
                let port = part.parse::<u16>().map_err(|_| format!("Invalid port: {}", part))?;
                ports.push(port);
            }
        }
        Ok(ports)
    }

    fn setup_ip(args: &str) -> Result<Ipv4Addr, String>  {
        args.parse::<Ipv4Addr>().map_err(|e| e.to_string())
    }

    fn setup_ip_in_file(path: &str) -> Result<Vec<Ipv4Addr>, String> {
        let mut ip: Vec<Ipv4Addr> = Vec::new();
        let file = File::open(path).map_err(|e| format!("error file {}", e))?;
        let lecteur = io::BufReader::new(file);

        for ligne in lecteur.lines() {
            let ligne_text = ligne.unwrap(); // a gerer aussi
            match ligne_text.trim().parse::<Ipv4Addr>() {
                Ok(valid_ip) => ip.push(valid_ip),
                Err(_) =>  println!("Wrong ip: {}", ligne_text),
            }
        }
        Ok(ip)
    }
    
    fn setup_speedup(args: &str) -> Result<u16, String>  {
        args.parse::<u16>().map_err(|e| e.to_string())
    }

    fn resolve_fqdn(args: &str) -> Result<Ipv4Addr, String> {
        (args, 0)
            .to_socket_addrs()
            .map_err(|e| format!("{e}"))?
            .find_map(|addr| match addr {
                SocketAddr::V4(v4) => Some(*v4.ip()),
                SocketAddr::V6(_) => None,
        })
        .ok_or_else(|| "aucune IPv4 trouvée".to_string())
    }
    
    fn print_helper() {
        println!("ft_nmap [OPTIONS]
        --help Print this help screen
        --ports ports to scan (eg: 1-10 or 1,2,3 or 1,5-15)
        --ip ip addresses to scan in dot format
        --file File name containing IP addresses to scan,
        --speedup [250 max] number of parallel threads to use
        --scan SYN/NULL/FIN/XMAS/ACK/UDP");
    }
    pub fn print_params(&self) {
        print!("ip: ");
        self.ip.iter().for_each(|x| print!("{} ", x));
        println!(); 
        print!("ports: ");
        self.ports.iter().for_each(|x| print!("{} ", x));
        println!(); 
        println!("speedup: {}", self.speedup);
        self.scan.iter().for_each(|x| print!("{} ", x));
        println!();
    }
}