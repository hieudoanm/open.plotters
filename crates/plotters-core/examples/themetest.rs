fn main() {
    let dir = format!("{}/pltmp/themes", std::env::var("HOME").unwrap());
    std::fs::create_dir_all(&dir).unwrap();
    for theme in plot::model::ThemeName::ALL {
        let spec = format!(
            r#"{{"type":"column","theme":"{}","title":"{}","values":[{{"label":"A","value":5}},{{"label":"B","value":8}},{{"label":"C","value":3}},{{"label":"D","value":6}}]}}"#,
            theme.as_str(),
            theme.as_str()
        );
        let out = plot::render_json(&spec).unwrap();
        std::fs::write(format!("{}/{}.svg", dir, theme.as_str()), &out.svg).unwrap();
    }
    // also a line chart for palette preview across series
    for theme in plot::model::ThemeName::ALL {
        let series: String = (0..4)
            .map(|s| {
                format!(
                    r#"{{"name":"s{}","points":[{}]}}"#,
                    s,
                    (0..6)
                        .map(|x| format!(r#"{{"x":{},"y":{}}}"#, x, (x * (s + 2) + s * 3) % 9 + 1))
                        .collect::<Vec<_>>()
                        .join(",")
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        let spec = format!(
            r#"{{"type":"line","theme":"{}","series":[{}]}}"#,
            theme.as_str(),
            series
        );
        let out = plot::render_json(&spec).unwrap();
        std::fs::write(format!("{}/{}-line.svg", dir, theme.as_str()), &out.svg).unwrap();
    }
    println!("done");
}
