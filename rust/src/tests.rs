use super::*;
fn run(s: &str) -> R<String> {
    let mut out = vec![];
    execute(s, &mut out)?;
    Ok(String::from_utf8(out).unwrap().replace("\r\n", "\n"))
}
#[test]
fn clock() {
    let s = include_str!("../examples/clock.luk");
    assert_eq!(run(s).unwrap(), "hellom world\n4 bje gye h\n");
    assert_eq!(
        run(&s.replace("clock = 4", "clock = 5")).unwrap(),
        "hellom world\n4 nahi baje h\n"
    )
}
#[test]
fn aliases() {
    for k in ["dikha", "dikhaa", "dekhao", "print"] {
        assert_eq!(run(&format!("{k}(2+3*4)")).unwrap(), "14\n");
    }
    assert_eq!(
        run("if false:\n  print(2)\nelse:\n  dikha(-4)").unwrap(),
        "-4\n"
    )
}
#[test]
fn legacy() {
    assert_eq!(
        run("rakh x = 0\njabtak x < 5\n  x = x + 1\nagar x == 5\n  dekhao x\nnahin_to\n  dekhao 0")
            .unwrap(),
        "5\n"
    )
}
#[test]
fn quoted() {
    assert_eq!(
        run("agar sach: dikha(\"a, b: #\") # ok").unwrap(),
        "a, b: #\n"
    )
}
#[test]
fn diagnostics() {
    for s in [
        "# test\nagar sach:",
        "#\n print(2)",
        "#\nprint(1/0)",
        "#\nprint(missing)",
        "#\nx = (3",
    ] {
        assert!(run(s).unwrap_err().starts_with("line 2:"))
    }
    assert!(run("while true:\n  x = 1").unwrap_err().contains("limit"))
}
#[test]
fn agents() {
    assert_eq!(run("a = agent(\"demo\", \"a\")\nb = sahayak(\"demo\", \"b\")\ndikha(pucho(a,\"x\"))\nprint(ask(b,\"y\"))\nprint(ask(a,\"z\"))").unwrap(),"[demo 1] x\n[demo 1] y\n[demo 2] z\n")
}
#[test]
fn local_chat() {
    use std::{
        io::{BufRead, BufReader, Read},
        net::TcpListener,
    };
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/api/chat", listener.local_addr().unwrap());
    let thread = std::thread::spawn(move || {
        for count in [2, 4] {
            let (mut stream, _) = listener.accept().unwrap();
            let mut rd = BufReader::new(&stream);
            let mut len = 0;
            loop {
                let mut line = String::new();
                assert!(rd.read_line(&mut line).unwrap() > 0);
                if line == "\r\n" {
                    break;
                }
                if let Some(n) = line.to_lowercase().strip_prefix("content-length:") {
                    len = n.trim().parse().unwrap()
                }
            }
            let mut bytes = vec![0; len];
            rd.read_exact(&mut bytes).unwrap();
            let req: Value = serde_json::from_slice(&bytes).unwrap();
            assert_eq!(req["messages"].as_array().unwrap().len(), count);
            assert_eq!(req["messages"][0]["role"], "system");
            if count == 4 {
                assert_eq!(req["messages"][2]["content"], "Namaste")
            }
            let res = json!({"message":{"content":"Namaste"}}).to_string();
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                res.len(),
                res
            )
            .unwrap()
        }
    });
    let mut a = Agent {
        model: "test".into(),
        history: vec![json!({"role":"system","content":"hello"})],
    };
    for _ in 0..2 {
        assert_eq!(a.ask("Hi", &url).unwrap(), "Namaste")
    }
    thread.join().unwrap()
}
#[test]
fn friends() {
    assert_eq!(
        run(include_str!("../examples/friends.luk")).unwrap(),
        "Namaste, Asha!\nNamaste, Kabir!\nNamaste, Noor!\n"
    )
}
#[test]
fn everyday() {
    assert_eq!(
        run(include_str!("../examples/everyday.luk")).unwrap(),
        "Hello, Asha!\nHello, Kabir!\nHello, Noor!\nWelcome!\nWelcome!\n"
    )
}
#[test]
fn conditions() {
    assert_eq!(run("maan lo age = sankhya(\"18\")\nagar age < 18 toh: bolo - kid\nwarna agar age barabar 18 hai toh: bolo - adult\nwarna: bolo - older").unwrap(),"adult\n");
    assert_eq!(
        run("say true or false and missing\nbolo jhooth aur missing\n3 baar: bolo - hi").unwrap(),
        "true\nfalse\nhi\nhi\nhi\n"
    )
}
#[test]
fn locals() {
    assert_eq!(
        run("x = 3\nkaam f(x):\n  jab tak sach:\n    wapas x + 1\nbolo f(8)\nbolo x").unwrap(),
        "9\n3\n"
    );
    assert_eq!(
        run("kaam greet(): bolo - Hello\ngreet()").unwrap(),
        "Hello\n"
    )
}
#[test]
fn mistakes() {
    for s in [
        "repeat -1: say 2",
        "har x mein 4: bolo x",
        "kaam f(a,a): wapas a",
        "return 4",
        "say number(\"oops\")",
        "say [3,",
    ] {
        assert!(run(s).is_err(), "{s}")
    }
}
#[test]
fn batch() {
    assert!(run(include_str!("../examples/batch.luk"))
        .unwrap()
        .contains("[demo 3]"))
}
