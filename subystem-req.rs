let client = reqwest::blocking::Client::new();
let response = client
    .post("https://your-aws-server.com/analyze")
    .basic_auth("ironclaw972", Some(&team_password_from_ui))
    .json(&serde_json::json!({ "subsystem": selected_subsystem }))
    .send()?;

let report_markdown = response.text()?;
