use heapless::String;

#[derive(Clone)]
pub struct WeatherSample {
    pub temp_f: f32,
    pub feels_like_f: f32,
    pub humidity: i32,
    pub wind_mph: f32,
    pub wind_deg: i32,
    pub condition: String<32>,
}

pub struct WeatherSnapshot {
    pub unix_time: Option<u64>,
    pub weather: Option<WeatherSample>,
}
