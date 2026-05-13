use reqwest;
use json;
use chrono::NaiveDateTime;
use serde::Deserialize;
use comfy_table::modifiers::UTF8_ROUND_CORNERS;
use comfy_table::presets::UTF8_FULL;
use comfy_table::{Cell, Color, Table};

#[derive(Deserialize)]
struct LocationResponse {
    latitude: f64,
    longitude: f64,
}

fn celcius_to_fahrenheit(celsius: f64) -> f64 {
    (celsius * 9.0 / 5.0) + 32.0
}

fn km_per_hour_to_miles_per_hour(km_per_hour: f64) -> f64 {
    km_per_hour * 0.621371
}

async fn get_weather_data(client: reqwest::Client, 
                          weather_api_url: String, 
                          latitude: f64, 
                          long: f64
                          ) -> Result<String, reqwest::Error> {
    let url = format!("{}?latitude={}&longitude={}&current=temperature_2m,relative_humidity_2m,wind_speed_10m&hourly=temperature_2m,relative_humidity_2m,wind_speed_10m", weather_api_url, latitude, long);

    let response = client.get(&url).send().await?;
    let text = response.text().await?;

    Ok(text)
}

fn format_hourly_time(timestamp: &str) -> String {
    match NaiveDateTime::parse_from_str(timestamp, "%Y-%m-%dT%H:%M") {
        Ok(dt) => dt.format("%I:%M %p").to_string(),
        Err(_) => timestamp.to_string(), // Return original if parsing fails
    }
}

async fn get_device_location(client: &reqwest::Client) -> Result<(f64, f64), reqwest::Error> {
    let url = "https://ipapi.co/8.8.8.8/json/"; // Using Google's public DNS IP for location lookup
    let response = client.get(url).header("User-agent", "rust-weather-app").send().await?;
    let loc: LocationResponse = response.json().await?;
    Ok((loc.latitude, loc.longitude))
}

fn print_weather_table(weather_data: json::JsonValue) {
    let current = &weather_data["current"];
    let mut table = Table::new();

    table.load_preset(UTF8_FULL).apply_modifier(UTF8_ROUND_CORNERS);

    table.set_header(vec![
        Cell::new("Time").fg(Color::Green),
        Cell::new("Temperature (°F)").fg(Color::Green),
        Cell::new("Humidity (%)").fg(Color::Green),
        Cell::new("Wind Speed (mph)").fg(Color::Green),
    ]);

    table.add_row(vec![
        Cell::new("Current").fg(Color::Blue),
        Cell::new(format!("{:.1}", celcius_to_fahrenheit(current["temperature_2m"].as_f64().unwrap_or(0.0)))).fg(Color::Blue),
        Cell::new(format!("{:.1}", km_per_hour_to_miles_per_hour(current["relative_humidity_2m"].as_f64().unwrap_or(0.0)))).fg(Color::Blue),
        Cell::new(format!("{:.1}", current["wind_speed_10m"].as_f64().unwrap_or(0.0))).fg(Color::Blue),
    ]);

    // get current time and show next 12 hours of forecast
    let hourly = &weather_data["hourly"];
    let current_time = chrono::Local::now().format("%Y-%m-%dT%H:00").to_string(); // Round to nearest hour
    let current_index = hourly["time"].members().position(|t| t.as_str()
        .unwrap_or("") == current_time).unwrap_or(0);
    for i in current_index..(current_index + 12).min(hourly["time"].len()) {
        let time = format_hourly_time(hourly["time"][i].as_str().unwrap_or("N/A"));
        let temp = celcius_to_fahrenheit(hourly["temperature_2m"][i].as_f64().unwrap_or(0.0));
        let humidity = km_per_hour_to_miles_per_hour(hourly["relative_humidity_2m"][i].as_f64().unwrap_or(0.0));
        let wind_speed_10m = hourly["wind_speed_10m"][i].as_f64().unwrap_or(0.0);
        table.add_row(vec![
            Cell::new(time).fg(Color::Yellow),
            Cell::new(format!("{:.1}", temp)).fg(Color::Yellow),
            Cell::new(format!("{:.1}", humidity)).fg(Color::Yellow),
            Cell::new(format!("{:.1}", wind_speed_10m)).fg(Color::Yellow)
        ]);
    }

    println!("\nWeather Summary:");
    println!("{}\n", table);
}

fn print_weather_data(weather_data: json::JsonValue) {
    println!("\nWeather data for the specified location:");
    // Open-Meteo nests current readings inside the "current" object block
    let current = &weather_data["current"];
    
    // Current
    println!("Temperature: {}°F", celcius_to_fahrenheit(current["temperature_2m"].as_f64().unwrap_or(0.0)));
    println!("Humidity: {}%", km_per_hour_to_miles_per_hour(current["relative_humidity_2m"].as_f64().unwrap_or(0.0)));
    println!("Wind Speed: {} mph", current["wind_speed_10m"]);

    // Forecast hourly    
    // println!("\nHourly Forecast:");
    // let hourly = &weather_data["hourly"];
    // for i in 0..hourly["time"].len() {
        // let time = format_hourly_time(hourly["time"][i].as_str().unwrap_or("N/A"));
        // let temp = celcius_to_fahrenheit(hourly["temperature_2m"][i].as_f64().unwrap_or(0.0));
        // let humidity = km_per_hour_to_miles_per_hour(hourly["relative_humidity_2m"][i].as_f64().unwrap_or(0.0));
        // let wind_speed = hourly["wind_speed_10m"][i].as_f64().
            // unwrap_or(0.0);
        // println!("Time: {}\n Temp: {}°F\n Humidity: {}%\n Wind Speed: {} mph\n", time, temp, humidity, wind_speed);
    // }
}

fn get_user_input() -> (f64, f64) {
    println!("Enter latitude:");

    let latitude: f64 = loop {
        let mut lat_input = String::new();
        std::io::stdin().read_line(&mut lat_input).expect("Failed to read line");
        match lat_input.trim().parse::<f64>() {
            Ok(latitude) => break latitude,
            Err(_) => println!("Please enter a valid decimal for latitude:"),
        }
    };

    println!("Enter longitude:");
    let longitude: f64 = loop {
        let mut long_input = String::new();
        std::io::stdin().read_line(&mut long_input).expect("Failed to read line");
        match long_input.trim().parse::<f64>() {
            Ok(longitude) => break longitude,
            Err(_) => println!("Please enter a valid decimal for longitude:"),
        }
    };

    (latitude, longitude)
}

#[tokio::main]
async fn main() {
    let weather_api_url: String = "https://api.open-meteo.com/v1/forecast".to_string();
    let client = reqwest::Client::new();

    match get_device_location(&client).await {
        Ok((latitude, longitude)) => {
            println!("Device location detected: Latitude: {}, Longitude: {}", latitude, longitude);
            match get_weather_data(client.clone(), weather_api_url.clone(), latitude, longitude).await {
                Ok(weather_json) => {
                    let weather_data = json::parse(&weather_json).expect("Failed to parse weather data");
                    print_weather_table(weather_data.clone());
                },
                Err(e) => eprintln!("Error fetching weather data: {}", e),
            }
        }
        Err(e) => {
            eprintln!("Error fetching device location: {}. Please enter location manually.", e);
            let (latitude, longitude) = get_user_input();
            match get_weather_data(client.clone(), weather_api_url.clone(), latitude, longitude).await {
                Ok(weather_json) => {
                    let weather_data = json::parse(&weather_json).expect("Failed to parse weather data");
                    print_weather_table(weather_data.clone());
                },
                Err(e) => eprintln!("Error fetching weather data: {}", e),
            }
        }
    };
}
