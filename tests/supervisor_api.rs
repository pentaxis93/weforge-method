//! The supervisor's API, reached through `curl`: a stand-in for `curl` records
//! its arguments and answers a body and a status.
mod support;

use std::collections::HashMap;
use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use serde_json::json;
use support::{Harness, stand_in};
use weforge_method::supervisor_api::{Api, Readiness, city_ready};

type Env = HashMap<OsString, OsString>;

struct Setup {
    harness: Harness,
    gc_home: PathBuf,
    city: PathBuf,
    args: PathBuf,
    env: Env,
}

impl Setup {
    fn new() -> Setup {
        let harness = Harness::new();
        let gc_home = harness.root.path().join("gc-home");
        let city = harness.root.path().join("cities").join("hearth");
        fs::create_dir_all(&gc_home).unwrap();
        fs::create_dir_all(&city).unwrap();
        let args = harness.root.path().join("curl-args");
        stand_in(
            &harness.bin.join("curl"),
            "printf '%s\\0' \"$@\" > \"$STUB_ARGS\"\nprintf '%s\\n%s' \"$STUB_BODY\" \"$STUB_STATUS\"\n",
        );
        let mut env: Env = harness
            .env()
            .into_iter()
            .map(|(key, value)| (key.into(), value.into()))
            .collect();
        env.insert("GC_HOME".into(), gc_home.clone().into_os_string());
        env.insert("STUB_ARGS".into(), args.clone().into_os_string());
        env.insert("STUB_BODY".into(), r#"{"ok":1}"#.into());
        env.insert("STUB_STATUS".into(), "409".into());
        Setup {
            harness,
            gc_home,
            city,
            args,
            env,
        }
    }

    fn supervisor_toml(&self, text: &str) {
        fs::write(self.gc_home.join("supervisor.toml"), text).unwrap();
    }

    fn api(&self) -> Api {
        Api::for_city(&self.city, &self.env).expect("an API for the city")
    }

    /// The arguments `curl` was last run with.
    fn curl_args(&self) -> Vec<String> {
        fs::read_to_string(&self.args)
            .expect("curl was run")
            .split_terminator('\0')
            .map(str::to_string)
            .collect()
    }
}

#[test]
fn the_address_is_read_from_gc_home() {
    let setup = Setup::new();
    setup.supervisor_toml("[supervisor]\nbind = \"10.1.2.3\"\nport = 9001\n");

    assert_eq!(setup.api().address(), "10.1.2.3:9001");
}

#[test]
fn the_defaults_stand_where_the_file_is_absent() {
    let setup = Setup::new();
    assert_eq!(setup.api().address(), "127.0.0.1:8372");

    // A key that is absent stands at its default alone.
    setup.supervisor_toml("[supervisor]\nport = 9002\n");
    assert_eq!(setup.api().address(), "127.0.0.1:9002");
    setup.supervisor_toml("[supervisor]\nbind = \"10.1.2.3\"\n");
    assert_eq!(setup.api().address(), "10.1.2.3:8372");
}

#[test]
fn an_any_address_bind_is_read_as_loopback() {
    let setup = Setup::new();
    setup.supervisor_toml("[supervisor]\nbind = \"0.0.0.0\"\nport = 8372\n");

    assert_eq!(setup.api().address(), "127.0.0.1:8372");
}

#[test]
fn gc_home_defaults_to_dot_gc_under_home() {
    let setup = Setup::new();
    let home = setup.harness.root.path().join("home");
    fs::create_dir_all(home.join(".gc")).unwrap();
    fs::write(
        home.join(".gc").join("supervisor.toml"),
        "[supervisor]\nport = 9003\n",
    )
    .unwrap();
    let mut env = setup.env.clone();
    env.remove(&OsString::from("GC_HOME"));
    env.insert("HOME".into(), home.into_os_string());

    let api = Api::for_city(&setup.city, &env).unwrap();

    assert_eq!(api.address(), "127.0.0.1:9003");
}

#[test]
fn a_malformed_file_is_an_error_naming_it() {
    let setup = Setup::new();
    setup.supervisor_toml("[supervisor\nport = \n");

    let error = Api::for_city(&setup.city, &setup.env).unwrap_err();

    assert!(error.to_string().contains("supervisor.toml"), "{error}");
}

#[test]
fn the_city_s_name_is_its_registered_name() {
    let setup = Setup::new();
    fs::write(
        setup.gc_home.join("cities.toml"),
        format!(
            "[[cities]]\npath = \"/elsewhere\"\nname = \"other\"\n\n[[cities]]\npath = \"{}\"\nname = \"registered\"\n",
            setup.city.display()
        ),
    )
    .unwrap();
    // The registration wins over the city's own file.
    fs::write(
        setup.city.join("city.toml"),
        "[workspace]\nname = \"own\"\n",
    )
    .unwrap();

    assert_eq!(setup.api().city(), "registered");
}

#[test]
fn an_unregistered_city_is_named_by_its_own_file_and_then_its_directory() {
    let setup = Setup::new();
    assert_eq!(setup.api().city(), "hearth");

    fs::write(
        setup.city.join("city.toml"),
        "[workspace]\nname = \"own\"\n",
    )
    .unwrap();
    assert_eq!(setup.api().city(), "own");

    // A city.toml that names none leaves the directory's name.
    fs::write(setup.city.join("city.toml"), "[workspace]\n").unwrap();
    assert_eq!(setup.api().city(), "hearth");
}

#[test]
fn a_write_carries_the_request_header() {
    let setup = Setup::new();
    let api = setup.api();

    api.post("/v0/x", &json!({"a": 1}), Duration::from_secs(7))
        .unwrap();
    let post = setup.curl_args();
    assert!(
        post.windows(2)
            .any(|pair| pair[0] == "--header" && pair[1] == "X-GC-Request: true"),
        "{post:?}"
    );
    assert!(post.contains(&r#"{"a":1}"#.to_string()), "{post:?}");

    api.get("/v0/x", Duration::from_secs(7)).unwrap();
    let get = setup.curl_args();
    assert!(
        !get.iter().any(|arg| arg.contains("X-GC-Request")),
        "{get:?}"
    );
}

#[test]
fn a_request_is_bounded_and_addressed() {
    let setup = Setup::new();
    setup.supervisor_toml("[supervisor]\nport = 9004\n");

    setup
        .api()
        .get("/v0/city/hearth/health", Duration::from_secs(5))
        .unwrap();

    let args = setup.curl_args();
    let at = |flag: &str| args.iter().position(|arg| arg == flag).expect(flag);
    assert_eq!(args[at("--max-time") + 1], "5");
    assert_eq!(args[at("--write-out") + 1], "\n%{http_code}");
    assert!(args.contains(&"--silent".to_string()));
    assert!(args.contains(&"--show-error".to_string()));
    assert_eq!(
        args.last().unwrap(),
        "http://127.0.0.1:9004/v0/city/hearth/health"
    );
}

#[test]
fn a_status_and_body_are_returned() {
    let setup = Setup::new();

    let (status, body) = setup
        .api()
        .post("/v0/x", &json!({}), Duration::from_secs(5))
        .unwrap();

    assert_eq!((status, body.as_str()), (409, r#"{"ok":1}"#));
}

#[test]
fn a_failed_curl_is_an_error_naming_what_failed() {
    let setup = Setup::new();
    stand_in(
        &setup.harness.bin.join("curl"),
        "echo 'curl: (7) Failed to connect' >&2\nexit 7\n",
    );

    let error = setup
        .api()
        .get("/v0/x", Duration::from_secs(5))
        .unwrap_err()
        .to_string();

    assert!(error.contains("Failed to connect"), "{error}");
}

#[test]
fn a_status_that_is_not_a_number_is_an_error() {
    let mut setup = Setup::new();
    setup.env.insert("STUB_STATUS".into(), "oops".into());

    let error = setup
        .api()
        .get("/v0/x", Duration::from_secs(5))
        .unwrap_err()
        .to_string();

    assert!(error.contains("status"), "{error}");
}

#[test]
fn a_city_the_supervisor_answers_for_is_ready() {
    let mut setup = Setup::new();
    setup.env.insert("STUB_STATUS".into(), "200".into());

    assert_eq!(city_ready(&setup.city, &setup.env), Readiness::Ready);
    assert_eq!(
        setup.curl_args().last().unwrap(),
        "http://127.0.0.1:8372/v0/city/hearth/health"
    );
}

#[test]
fn a_404_is_a_city_not_yet_ready() {
    let mut setup = Setup::new();
    setup.env.insert("STUB_STATUS".into(), "404".into());

    assert_eq!(city_ready(&setup.city, &setup.env), Readiness::NotYet);
}

#[test]
fn any_other_status_is_not_a_city_starting() {
    for status in ["500", "503", "409"] {
        let mut setup = Setup::new();
        setup.env.insert("STUB_STATUS".into(), status.into());

        assert_eq!(city_ready(&setup.city, &setup.env), Readiness::Ready);
    }
}

#[test]
fn a_refused_connection_or_a_timeout_is_no_answer() {
    let setup = Setup::new();
    stand_in(
        &setup.harness.bin.join("curl"),
        "echo 'curl: (7) Failed to connect' >&2\nexit 7\n",
    );
    assert_eq!(city_ready(&setup.city, &setup.env), Readiness::NoAnswer);

    stand_in(
        &setup.harness.bin.join("curl"),
        "echo 'curl: (28) Operation timed out' >&2\nexit 28\n",
    );
    assert_eq!(city_ready(&setup.city, &setup.env), Readiness::NoAnswer);
}

#[test]
fn an_address_that_cannot_be_found_is_no_answer() {
    let setup = Setup::new();
    setup.supervisor_toml("this is not [toml");

    assert_eq!(city_ready(&setup.city, &setup.env), Readiness::NoAnswer);
}
