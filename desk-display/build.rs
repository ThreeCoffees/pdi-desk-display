fn main() {
    setup_env();
    preprocess_config_html();
    linker_be_nice();
    println!("cargo:rustc-link-arg-tests=-Tembedded-test.x");
    println!("cargo:rustc-link-arg=-Tdefmt.x");
    // make sure linkall.x is the last linker script (otherwise might cause problems with flip-link)
    println!("cargo:rustc-link-arg=-Tlinkall.x");
}

fn setup_env() {
    println!("cargo:rerun-if-changed=.env");

    dotenvy::dotenv().expect("Failed to load .env");

    for key in ["WIFI_SSID", "WIFI_PASSWORD"] {
        println!("cargo:rerun-if-env-changed={key}");
        let value =
            std::env::var(key).unwrap_or_else(|_| panic!("Missing environment variable: {key}"));
        println!("cargo:rustc-env={key}={value}");
    }

    for (key, default) in [
        ("AP_IP", None),
        ("AP_SUBNET_MASK", None),
        ("AP_GATEWAY", None),
        ("AP_DNS_SERVER", None),
        ("DHCP_CLIENT_IP", None),
        ("DHCP_POOL_END", Some("192.168.2.200")),
    ] {
        println!("cargo:rerun-if-env-changed={key}");
        let value = match std::env::var(key) {
            Ok(v) => v,
            Err(_) => {
                if let Some(def) = default {
                    def.to_string()
                } else {
                    panic!("Missing environment variable: {key}");
                }
            }
        };
        println!("cargo:rustc-env={key}={value}");
    }
}

fn preprocess_config_html() {
    println!("cargo:rerun-if-changed=web/config.html");

    let manifest_dir =
        std::env::var_os("CARGO_MANIFEST_DIR").expect("Cargo did not provide CARGO_MANIFEST_DIR");
    let manifest_dir = std::path::PathBuf::from(manifest_dir);
    let config_path = manifest_dir.join("web/config.html");
    let mut html = std::fs::read_to_string(&config_path)
        .unwrap_or_else(|error| panic!("Failed to read {}: {error}", config_path.display()));
    let ap_ip = std::env::var("AP_IP").expect("Missing environment variable: AP_IP");
    let escaped_ap_ip = escape_html_attribute(&ap_ip);
    html = replace_once(&html, "{{AP_IP}}", &escaped_ap_ip);

    let wifi_ssid = std::env::var("WIFI_SSID").expect("Missing environment variable: WIFI_SSID");
    let wifi_password =
        std::env::var("WIFI_PASSWORD").expect("Missing environment variable: WIFI_PASSWORD");
    let escaped_wifi_ssid = escape_html_attribute(&wifi_ssid);
    html = replace_once(&html, "{{WIFI_SSID}}", &escaped_wifi_ssid);
    let escaped_wifi_password = escape_html_attribute(&wifi_password);
    html = replace_once(&html, "{{WIFI_PASSWORD}}", &escaped_wifi_password);

    let cfg = minify_html::Cfg {
        minify_js: true,
        minify_css: true,
        ..Default::default()
    };
    let minified = minify_html::minify(html.as_bytes(), &cfg);

    let output_dir = manifest_dir.join("web/out");
    std::fs::create_dir_all(&output_dir)
        .unwrap_or_else(|error| panic!("Failed to create {}: {error}", output_dir.display()));
    let output_path = output_dir.join("config.html");
    std::fs::write(&output_path, minified)
        .unwrap_or_else(|error| panic!("Failed to write {}: {error}", output_path.display()));
}

fn replace_once(source: &str, marker: &str, replacement: &str) -> String {
    let occurrences = source.matches(marker).count();
    assert_eq!(
        occurrences, 1,
        "Expected exactly one occurrence of environment placeholder {marker:?}, found {occurrences}"
    );
    source.replacen(marker, replacement, 1)
}

fn escape_html_attribute(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn linker_be_nice() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 1 {
        let kind = &args[1];
        let what = &args[2];

        match kind.as_str() {
            "undefined-symbol" => match what.as_str() {
                what if what.starts_with("_defmt_") => {
                    eprintln!();
                    eprintln!(
                        "💡 `defmt` not found - make sure `defmt.x` is added as a linker script and you have included `use defmt_rtt as _;`"
                    );
                    eprintln!();
                }
                "_stack_start" => {
                    eprintln!();
                    eprintln!("💡 Is the linker script `linkall.x` missing?");
                    eprintln!();
                }
                what if what.starts_with("esp_rtos_") => {
                    eprintln!();
                    eprintln!(
                        "💡 `esp-radio` has no scheduler enabled. Make sure you have initialized `esp-rtos` or provided an external scheduler."
                    );
                    eprintln!();
                }
                "embedded_test_linker_file_not_added_to_rustflags" => {
                    eprintln!();
                    eprintln!(
                        "💡 `embedded-test` not found - make sure `embedded-test.x` is added as a linker script for tests"
                    );
                    eprintln!();
                }
                "free"
                | "malloc"
                | "calloc"
                | "get_free_internal_heap_size"
                | "malloc_internal"
                | "realloc_internal"
                | "calloc_internal"
                | "free_internal" => {
                    eprintln!();
                    eprintln!(
                        "💡 Did you forget the `esp-alloc` dependency or didn't enable the `compat` feature on it?"
                    );
                    eprintln!();
                }
                _ => (),
            },
            // we don't have anything helpful for "missing-lib" yet
            _ => {
                std::process::exit(1);
            }
        }

        std::process::exit(0);
    }

    println!(
        "cargo:rustc-link-arg=--error-handling-script={}",
        std::env::current_exe().unwrap().display()
    );
}
