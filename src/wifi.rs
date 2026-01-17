//! Phase 8 Wi-Fi scaffold.
//!
//! When the `wifi` feature is enabled, we initialize the radio and run a basic
//! scan to enumerate nearby networks (first step toward Phase 8 connect/IP/HTTP).

use esp_println::println;
use crate::weather::WeatherSnapshot;

#[cfg(feature = "wifi")]
#[path = "../wifi.local.rs"]
mod wifi_local;

#[cfg(feature = "wifi")]
use {
    crate::time::hms_from_unix,
    crate::weather::WeatherSample,
    blocking_network_stack::Stack,
    embedded_io::{Read, Write},
    esp_hal::{peripherals::WIFI, time::{Duration, Instant}},
    esp_radio::wifi::{
        ap::AccessPointInfo,
        scan::{ScanConfig, ScanTypeConfig},
        sta::StationConfig,
        ModeConfig,
    },
    core::net::Ipv4Addr,
    heapless::String,
    smoltcp::{
        iface::{SocketSet, SocketStorage},
        socket::dns::DnsQuery,
        socket::dhcpv4,
        socket::udp::PacketMetadata,
        wire::DnsQueryType,
        wire::{DhcpOption, IpAddress},
    },
    esp_hal::rng::Rng,
};

#[cfg(feature = "wifi")]
pub fn start_phase8_scan(wifi: WIFI) -> WeatherSnapshot {
    let mut snapshot = WeatherSnapshot {
        unix_time: None,
        weather: None,
    };
    println!("[WIFI] init + scan starting (feature `wifi` enabled)");

    let (mut controller, interfaces) = match esp_radio::wifi::new(wifi, Default::default()) {
        Ok(parts) => parts,
        Err(e) => {
            println!("[WIFI] new() failed: {:?}", e);
            return snapshot;
        }
    };

    if let Err(e) = controller.set_config(&ModeConfig::Station(StationConfig::default())) {
        println!("[WIFI] set_config failed: {:?}", e);
        return snapshot;
    }

    if let Err(e) = controller.start() {
        println!("[WIFI] start failed: {:?}", e);
        return snapshot;
    }

    let scan_config = ScanConfig::default()
        .with_show_hidden(true)
        .with_max(32)
        .with_scan_type(ScanTypeConfig::Active {
            min: Duration::from_millis(40),
            max: Duration::from_millis(120),
        });

    match controller.scan_with_config(scan_config) {
        Ok(aps) => log_scan_results(&aps),
        Err(e) => println!("[WIFI] scan failed: {:?}", e),
    }

    let station_config = ModeConfig::Station(
        StationConfig::default()
            .with_ssid(wifi_local::WIFI_SSID.into())
            .with_password(wifi_local::WIFI_PASS.into()),
    );
    if let Err(e) = controller.set_config(&station_config) {
        println!("[WIFI] set_config (station) failed: {:?}", e);
        return snapshot;
    }

    if let Err(e) = controller.connect() {
        println!("[WIFI] connect start failed: {:?}", e);
        return snapshot;
    }

    println!("[WIFI] connecting to {}...", wifi_local::WIFI_SSID);
    let connect_start = Instant::now();
    loop {
        if connect_start.elapsed() >= Duration::from_millis(10_000) {
            println!("[WIFI] connect timeout");
            break;
        }

        match controller.is_connected() {
            Ok(true) => {
                println!("[WIFI] connected");
                break;
            }
            Err(e) => {
                println!("[WIFI] connect failed: {:?}", e);
                break;
            }
            Ok(false) => spin_delay(Duration::from_millis(250)),
        }
    }

    let mut device = interfaces.station;
    let iface = create_interface(&mut device);
    // Reserve space for DHCP + DNS + UDP + TCP sockets.
    let mut socket_set_entries: [SocketStorage; 4] = Default::default();
    let mut socket_set = SocketSet::new(&mut socket_set_entries[..]);
    let mut dhcp_socket = dhcpv4::Socket::new();
    dhcp_socket.set_outgoing_options(&[DhcpOption {
        kind: 12,
        data: b"waveshare1-9",
    }]);
    socket_set.add(dhcp_socket);

    let rng = Rng::new();
    let now = || Instant::now().duration_since_epoch().as_millis();
    let stack = Stack::new(iface, device, socket_set, now, rng.random());

    println!("[WIFI] waiting for DHCP...");
    let dhcp_start = Instant::now();
    let mut ip_info = None;
    loop {
        stack.work();
        if stack.is_iface_up() {
            let info = stack.get_ip_info();
            println!("[WIFI] got ip {:?}", info);
            ip_info = info.ok();
            break;
        }
        if dhcp_start.elapsed() >= Duration::from_millis(15_000) {
            println!("[WIFI] DHCP timeout");
            break;
        }
        spin_delay(Duration::from_millis(250));
    }

    let mut dns_queries: [Option<DnsQuery>; 2] = Default::default();
    if let Some(info) = ip_info {
        let dns_ip = info
            .dns
            .or(info.secondary_dns)
            .unwrap_or(info.subnet.gateway);
        let dns_servers = [IpAddress::from(dns_ip)];
        stack.configure_dns(&dns_servers, &mut dns_queries);
    }

    let mut udp_rx_meta = [PacketMetadata::EMPTY; 4];
    let mut udp_tx_meta = [PacketMetadata::EMPTY; 4];
    let mut udp_rx_buf = [0u8; 128];
    let mut udp_tx_buf = [0u8; 128];
    if let Some(unix) = ntp_sync(
        &stack,
        &mut udp_rx_meta,
        &mut udp_rx_buf,
        &mut udp_tx_meta,
        &mut udp_tx_buf,
    ) {
        let (h, m, s) = hms_from_unix(unix as i64);
        println!("[NTP] unix {} (UTC {:02}:{:02}:{:02})", unix, h, m, s);
        snapshot.unix_time = Some(unix);
    } else {
        println!("[NTP] sync failed");
    }

    let mut socket_rx = [0u8; 2048];
    let mut socket_tx = [0u8; 512];
    let mut read_buf = [0u8; 512];
    if let Some(weather) = fetch_weather(&stack, &mut socket_rx, &mut socket_tx, &mut read_buf) {
        println!(
            "[WEATHER] {} temp {:.1}F feels {:.1}F hum {}% wind {:.1} mph {}deg",
            weather.condition, weather.temp_f, weather.feels_like_f, weather.humidity, weather.wind_mph, weather.wind_deg
        );
        snapshot.weather = Some(weather);
    } else {
        println!("[WEATHER] fetch failed");
    }

    snapshot
}

#[cfg(feature = "wifi")]
fn log_scan_results(aps: &[AccessPointInfo]) {
    if aps.is_empty() {
        println!("[WIFI] no networks found");
        return;
    }

    println!("[WIFI] found {} networks:", aps.len());
    for ap in aps {
        println!(
            "[WIFI] ch {:02} rssi {:4} ssid {}",
            ap.channel, ap.signal_strength, ap.ssid
        );
    }
}

#[cfg(feature = "wifi")]
fn spin_delay(duration: Duration) {
    let start = Instant::now();
    while start.elapsed() < duration {}
}

#[cfg(feature = "wifi")]
fn timestamp() -> smoltcp::time::Instant {
    smoltcp::time::Instant::from_micros(
        Instant::now().duration_since_epoch().as_micros() as i64,
    )
}

#[cfg(feature = "wifi")]
fn create_interface(
    device: &mut esp_radio::wifi::WifiDevice,
) -> smoltcp::iface::Interface {
    smoltcp::iface::Interface::new(
        smoltcp::iface::Config::new(smoltcp::wire::HardwareAddress::Ethernet(
            smoltcp::wire::EthernetAddress::from_bytes(&device.mac_address()),
        )),
        device,
        timestamp(),
    )
}

#[cfg(feature = "wifi")]
fn ntp_sync<'a, D>(
    stack: &Stack<'a, D>,
    rx_meta: &'a mut [PacketMetadata],
    rx_buf: &'a mut [u8],
    tx_meta: &'a mut [PacketMetadata],
    tx_buf: &'a mut [u8],
) -> Option<u64>
where
    D: smoltcp::phy::Device,
{
    let server_ip = resolve_ipv4(stack, "pool.ntp.org")?;
    let mut udp = stack.get_udp_socket(rx_meta, rx_buf, tx_meta, tx_buf);

    if udp.bind(12345).is_err() {
        return None;
    }

    let mut packet = [0u8; 48];
    packet[0] = 0x1b;
    if udp.send(IpAddress::Ipv4(server_ip), 123, &packet).is_err() {
        return None;
    }

    let start = Instant::now();
    loop {
        if start.elapsed() >= Duration::from_millis(2_000) {
            return None;
        }
        match udp.receive(&mut packet) {
            Ok((len, _, _)) if len >= 48 => {
                let secs = u32::from_be_bytes([packet[40], packet[41], packet[42], packet[43]]);
                let unix = secs as u64;
                if unix >= 2_208_988_800 {
                    return Some(unix - 2_208_988_800);
                }
                return None;
            }
            _ => spin_delay(Duration::from_millis(50)),
        }
    }
}

#[cfg(feature = "wifi")]
fn fetch_weather<'a, D>(
    stack: &Stack<'a, D>,
    socket_rx: &'a mut [u8],
    socket_tx: &'a mut [u8],
    read_buf: &'a mut [u8],
) -> Option<WeatherSample>
where
    D: smoltcp::phy::Device,
{
    let api_ip = resolve_ipv4(stack, "api.openweathermap.org")?;
    let mut socket = stack.get_socket(socket_rx, socket_tx);
    if socket.open(IpAddress::Ipv4(api_ip), 80).is_err() {
        return None;
    }

    let mut request: String<256> = String::new();
    use core::fmt::Write as _;
    let _ = write!(
        request,
        "GET /data/2.5/weather?zip=63301,us&appid={}&units=imperial HTTP/1.0\r\nHost: api.openweathermap.org\r\nConnection: close\r\n\r\n",
        wifi_local::OPENWEATHER_API_KEY
    );

    if socket.write(request.as_bytes()).is_err() || socket.flush().is_err() {
        socket.disconnect();
        return None;
    }

    let mut response = [0u8; 2048];
    let mut response_len: usize = 0;
    let deadline = Instant::now() + Duration::from_millis(4_000);
    while Instant::now() < deadline {
        stack.work();
        match socket.read(read_buf) {
            Ok(0) => break,
            Ok(n) => {
                let copy_len = core::cmp::min(n, response.len().saturating_sub(response_len));
                response[response_len..response_len + copy_len]
                    .copy_from_slice(&read_buf[..copy_len]);
                response_len = response_len.saturating_add(copy_len);
            }
            Err(_) => spin_delay(Duration::from_millis(50)),
        }
    }
    socket.disconnect();

    parse_weather_response(&response[..response_len])
}

#[cfg(feature = "wifi")]
fn resolve_ipv4<D>(stack: &Stack<'_, D>, host: &str) -> Option<Ipv4Addr>
where
    D: smoltcp::phy::Device,
{
    let addrs = stack.dns_query(host, DnsQueryType::A).ok()?;
    let addr = addrs.into_iter().next()?;
    let IpAddress::Ipv4(ipv4) = addr;
    Some(Ipv4Addr::from(ipv4))
}

#[cfg(feature = "wifi")]
fn parse_weather_response(buf: &[u8]) -> Option<WeatherSample> {
    let text = core::str::from_utf8(buf).ok()?;
    let body = match text.find("\r\n\r\n") {
        Some(idx) => &text[idx + 4..],
        None => text,
    };

    let temp_f = parse_number_after(body, "\"temp\":")?;
    let feels_like_f = parse_number_after(body, "\"feels_like\":")?;
    let humidity = parse_number_after(body, "\"humidity\":")? as i32;
    let wind_mph = parse_number_after(body, "\"speed\":")?;
    let wind_deg = parse_number_after(body, "\"deg\":")? as i32;
    let condition = parse_string_after(find_after(body, "\"weather\"")?, "\"main\":\"")?;

    Some(WeatherSample {
        temp_f,
        feels_like_f,
        humidity,
        wind_mph,
        wind_deg,
        condition,
    })
}

#[cfg(feature = "wifi")]
fn parse_number_after(text: &str, key: &str) -> Option<f32> {
    let rest = find_after(text, key)?;
    parse_number(rest)
}

#[cfg(feature = "wifi")]
fn parse_number(text: &str) -> Option<f32> {
    let mut end = 0;
    for (idx, ch) in text.char_indices() {
        if ch.is_ascii_digit() || ch == '-' || ch == '.' {
            end = idx + ch.len_utf8();
        } else if end > 0 {
            break;
        } else {
            break;
        }
    }
    if end == 0 {
        return None;
    }
    text[..end].parse::<f32>().ok()
}

#[cfg(feature = "wifi")]
fn parse_string_after(text: &str, key: &str) -> Option<String<32>> {
    let rest = find_after(text, key)?;
    let end = rest.find('"')?;
    let mut out: String<32> = String::new();
    let _ = out.push_str(&rest[..end]);
    Some(out)
}

#[cfg(feature = "wifi")]
fn find_after<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.find(key).map(|idx| &text[idx + key.len()..])
}

#[cfg(not(feature = "wifi"))]
pub fn start_phase8_scan() -> WeatherSnapshot {
    println!("[WIFI] Phase 8 placeholder: build with --features wifi to scan/connect");
    WeatherSnapshot {
        unix_time: None,
        weather: None,
    }
}

#[cfg(feature = "wifi")]
pub fn tz_offset_secs() -> i32 {
    wifi_local::TZ_OFFSET_SECS
}

#[cfg(not(feature = "wifi"))]
pub fn tz_offset_secs() -> i32 {
    0
}
