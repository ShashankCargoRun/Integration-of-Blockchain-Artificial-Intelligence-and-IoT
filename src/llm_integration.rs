use reqwest::Client;
use serde_json::{json, Value};
use std::error::Error;
use crate::iot_device::SensorData;

pub struct LLMAnalyzer {
    api_key: String,
    client: Client,
}

impl LLMAnalyzer {
    pub fn new(api_key: String) -> Self {
        LLMAnalyzer {
            api_key,
            client: Client::new(),
        }
    }
    
    pub async fn analyze_sensor_data(
        &self,
        sensor_data: &[SensorData]
    ) -> Result<String, Box<dyn Error>> {
        if sensor_data.is_empty() {
            return Ok("No data to analyze".to_string());
        }
        
        // Create a structured representation of the data
        let data_points = sensor_data.iter()
            .take(10) // Limit to 10 data points
            .map(|d| format!(
                "Time: {}, Device: {}, Temp: {:.1}°C, Humidity: {:.1}%",
                d.timestamp, d.device_id, d.temperature, d.humidity
            ))
            .collect::<Vec<String>>()
            .join("\n");
        
        let prompt = format!(
            "Analyze this IoT sensor data:\n\n{}\n\nProvide a brief analysis of patterns and anomalies.",
            data_points
        );
        
        let response = self.client.post("https://api.openai.com/v1/chat/completions")
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&json!({
                "model": "gpt-3.5-turbo",
                "messages": [{"role": "user", "content": prompt}],
                "temperature": 0.7,
                "max_tokens": 500
            }))
            .send()
            .await?;
        
        let response_json: Value = response.json().await?;
        
        // Extract the response content
        if let Some(choices) = response_json.get("choices") {
            if let Some(first_choice) = choices.get(0) {
                if let Some(message) = first_choice.get("message") {
                    if let Some(content) = message.get("content") {
                        if let Some(content_str) = content.as_str() {
                            return Ok(content_str.to_string());
                        }
                    }
                }
            }
        }
        
        Ok("Failed to parse LLM response".to_string())
    }
}