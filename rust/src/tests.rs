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
#[test]
fn scalars() {
    assert_eq!(run("int a=4; float b=1.5; char c='A'; bool d=sach; text s=\"x;#\"; var t=null; a+=3\nbolo a+b; bolo c; bolo d; bolo s; bolo t").unwrap(),"8.5\nA\ntrue\nx;#\nnull\n");
    assert_eq!(run("x: int=2; x *= 6; x %= 5; print(x)").unwrap(), "2\n")
}
#[test]
fn constants_and_types() {
    for s in [
        "const x=1; x+=1",
        "sthir xs=[1]; xs.push(2)",
        "const x=[2]; x[0]=1",
        "int a=1.5",
        "int a=2; a='bad'",
        "char c='xy'",
        "array xs=[1]; xs=[1,2]",
        "bool b=0",
    ] {
        assert!(run(s).is_err(), "{s}")
    }
}
#[test]
fn arrays() {
    assert_eq!(
        run("array a = array(3,0); a[1]=5; a[-1]+=8; bolo a; bolo sum(a)").unwrap(),
        "[0, 5, 8]\n13\n"
    );
    assert_eq!(
        run("v=[[1,2],[3,4]]; v[1][0]*=4; bolo v[1][0]; bolo 'भारत'[0]").unwrap(),
        "12\nभ\n"
    )
}
#[test]
fn chain() {
    assert_eq!(run("linkedlist a=[2,4]; a.push_front(1); a.insert(2,3); a.push_back(5); print(a.pop_front()); print(remove(a,1)); a[1]=7; a.reverse(); print(a); print(a.pop())").unwrap(),"1\n3\n[5, 7, 2]\n2\n")
}
#[test]
fn map_values() {
    assert_eq!(run("d={\n 'a':[1,2,], # comment\n 'b':3,\n}\nd['a'][1]+=6; d['c']=9; bolo d['a']; bolo keys(d); print(d.get('z',0))").unwrap(),"[1, 8]\n[a, b, c]\n0\n")
}
#[test]
fn lifo_fifo() {
    assert_eq!(run("s=stack(); q=queue(); for i in [1,2]: s.push(i)\nq.enqueue(1); q.enqueue(2); bolo s.pop(); bolo q.dequeue(); bolo q.peek()").unwrap(),"2\n1\n2\n");
}
#[test]
fn sets() {
    assert_eq!(
        run("xs=set([1,1,2]); xs.add(3); xs.remove(2); print(xs.contains(1)); bolo xs").unwrap(),
        "true\n[1, 3]\n"
    );
}
#[test]
fn separators() {
    assert_eq!(
        run("a=[\n  1,\n  2,\n]; b=[3]; bolo a+b; print('x;y:#')").unwrap(),
        "[1, 2, 3]\nx;y:#\n"
    );
    assert!(run("a=[\n 1,\n]\nbolo a[12]")
        .unwrap_err()
        .contains("line 4"));
}
#[test]
fn controls() {
    assert_eq!(run("x=0\nfor i in range(12):\n  if i==2: continue\n  agar i==5: ruko\n  x+=i\nbolo x; print(range(5,0,-2)); print(!false && true || false)").unwrap(),"8\n[5, 3, 1]\ntrue\n");
    assert_eq!(
        run("x=0\nrepeat 3:\n  while true:\n    x+=1\n    break\nbolo x").unwrap(),
        "3\n"
    )
}
#[test]
fn copies() {
    assert_eq!(
        run("kaam change(x):\n  x[0]=4\n  wapas x\nconst x=[1]; bolo change(x); bolo x").unwrap(),
        "[4]\n[1]\n"
    )
}
#[test]
fn safeguards() {
    for s in [
        "xs=[1]; xs[1]=2",
        "range(1,2,0)",
        "q=queue(); q.dequeue()",
        "a=array(4); a.push(1)",
        "a=linkedlist(); a.remove(0)",
        "xs=[1]; bolo xs[0.5]",
        "break",
        "continue",
        "x=[1)",
        "d={}; bolo d['a']",
        "a=1; a/=0",
        "x=range(100001)",
    ] {
        assert!(run(s).is_err(), "{s}")
    }
}
#[test]
fn text_math() {
    assert_eq!(run("words=' hi luk '.trim().upper().split(' '); bolo words.join('-'); print(max([2,4])); print(sqrt(9))").unwrap(),"HI-LUK\n4\n3\n")
}

#[test]
fn method_aliases() {
    assert_eq!(run("set ids=[1,1,2]; dict d={'count':len(ids)}; print('count',d['count']); str x='abc'; bolo x[-1]").unwrap(),"count 2\nc\n")
}
#[test]
fn app_example() {
    assert_eq!(
        run(&bundle::load("examples/app.luk").unwrap()).unwrap(),
        "[1, 4, 16, 25, 36]\n"
    )
}
#[test]
fn offline_queue() {
    assert!(run(include_str!("../examples/agent_queue.luk"))
        .unwrap()
        .contains("[demo 3] Ab Hindi mein"))
}
#[test]
fn module_errors() {
    let dir = std::env::current_dir()
        .unwrap()
        .join("target")
        .join(format!("module-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("self.luk");
    std::fs::write(&path, "import \"self.luk\"").unwrap();
    assert!(bundle::load(path.to_str().unwrap())
        .unwrap_err()
        .contains("cyclic"));
    std::fs::write(&path, "import \"no-such.luk\"").unwrap();
    assert!(bundle::load(path.to_str().unwrap()).is_err());
}

#[test]
fn objects() {
    assert_eq!(run("class Point(x,y):\n  function total(self): return self.x+self.y\np=Point(2,4); p.x+=3; print(p.total())").unwrap(),"9\n");
}
#[test]
fn errors() {
    assert_eq!(run("try:\n  print(1/0)\ncatch err:\n  print(err.contains('zero'))\nkoshish: throw 'oops'\npakdo e: bolo e.contains('oops')").unwrap(),"true\ntrue\n");
}
#[test]
fn structures4() {
    assert_eq!(run("h=heap([2,5,3]); h.push(6); print(h.pop()); print(h.peek()); t=tree([2,1,2]); t.add(3); print(list(t))").unwrap(),"6\n5\n[1, 2, 3]\n");
    assert_eq!(run("g=graph(); g.edge('a','b'); g.connect('b','c'); print(g.path('a','c')); print(g.path('c','a'))").unwrap(),"[a, b, c]\nnull\n")
}
#[test]
fn concurrency() {
    assert_eq!(run("kaam square(x): wapas x*x\na=async('square',5); b=spawn('square',6); print(await(b)+await(a))").unwrap(),"61\n");
    assert!(
        run("kaam fail(): throw 'worker error'\nj=spawn('fail'); print(await(j))")
            .unwrap_err()
            .contains("worker error")
    );
}
#[test]
fn tiny_luk() {
    assert_eq!(tiny::complete("what is a queue?"), "First in first out.");
    assert_eq!(
        tiny::complete("how to repeat"),
        "repeat 3 times: say - Hello"
    );
}
#[test]
fn file_guards() {
    for s in [
        "read_file('../x')",
        "write_file('a.exe','x')",
        "db_put('test.txt','k','v')",
    ] {
        assert!(run(s).is_err())
    }
}

#[test]
fn isolated_workers() {
    for s in [
        "function f(x): return x\nagent1=agent('demo','test'); j=spawn('f',[agent1])",
        "function f(): return agent('demo','x')\nj=spawn('f'); print(await(j))",
        "function f(): return 3\nj=spawn('f')",
        "function f(): return 5\nj=spawn('f'); print(await(j)); print(await(j))",
    ] {
        assert!(run(s).is_err(), "{s}")
    }
}
#[test]
fn tiny_examples() {
    for (s, expected) in [
        ("how to print", "print(value)"),
        ("what is luk", "Luk is a programming language."),
        ("luk kya hai", "Luk ek programming language hai."),
        ("create a queue", "tasks = queue()"),
    ] {
        assert_eq!(tiny::complete(s), expected)
    }
}
#[test]
fn class_values() {
    assert_eq!(run("varg Book(name):\n  kaam title(self): wapas self.name\nx=Book('abc'); y=x; y.name='xyz'; print(x.title(),y.title())").unwrap(),"abc xyz\n")
}
#[test]
fn async_failure_can_be_caught() {
    assert_eq!(run("function bad(): throw 'problem'\nj=spawn('bad')\ntry: print(await(j))\ncatch e: print(e.contains('problem'))").unwrap(),"true\n")
}

#[test]
fn luk_messages_and_functions() {
    assert_eq!(
        run(
            "naam <- Asha\nkaam double lo x\n    wapas x * 2\nlikho - Namaste {naam}, {double(5)}!"
        )
        .unwrap(),
        "Namaste Asha, 10!\n"
    );
    assert!(run("likho - {missing}").is_err());
    assert!(run("likho - {1 + }").is_err());
}
#[test]
fn luk_data_flow() {
    let code="kaam twice lo x\n    wapas x * 2\nkaam big lo x\n    wapas x > 3\nkaam add2 lo a, b\n    wapas a + b\nxs = [1, 2, 3]\nys = badlo(xs, twice)\nbolo chuno(ys, big)\nbolo reduce(ys, add2, 0)\nbolo any(ys, big)\nbolo all(xs, big)\nbolo map([], twice)\nbolo map()";
    assert_eq!(run(code).unwrap(), "[4, 6]\n12\ntrue\nfalse\n[]\n{}\n");
    assert!(run("bolo filter([], \"missing\")").is_err());
}
#[test]
fn luk_data_tools() {
    assert_eq!(run("bolo median([8, 2, 5, 4])\nbolo ausat([1, 3])\nbolo stdev([1, 3])\nbolo slice(\"a🌙bc\", 1, -1)\nbolo sorted([4,2,3])\nbolo flatten([[1],[2]])\nbolo from_json(to_json({\"x\": [7]}))[\"x\"][0]").unwrap(),"4.5\n2\n1\n🌙b\n[2, 3, 4]\n[1, 2]\n7\n");
    assert!(run("bolo log(-3)").is_err());
    assert!(run("bolo mean([])").is_err());
}

#[test]
fn expressions_in_text_and_old_programs() {
    assert_eq!(
        run("x = 4\nnaam <- Asha\nlikho - {naam} has {x + 5} apples\nbolo - {naam}").unwrap(),
        "Asha has 9 apples\n{naam}\n"
    );
    assert_eq!(
        run("bot = llm(\"demo\", \"role\")\nbolo prompt(bot,\"test\")").unwrap(),
        "[demo 1] test\n"
    );
    assert!(run("x = from_json(\"broken\")").is_err());
    assert_eq!(run("bolo slice([1,2,3],-2,10)\nbolo zip([1,2],[3])\nbolo words(\"A   B\")\nbolo count(\"abab\", \"ab\")").unwrap(),"[2, 3]\n[[1, 3]]\n[A, B]\n2\n");
}
#[test]
fn samples_check() {
    for src in [
        include_str!("../examples/mentor.luk"),
        include_str!("../examples/data.luk"),
        include_str!("../examples/boli.luk"),
    ] {
        parse(src).unwrap();
    }
}

#[test]
fn pipelines_and_power() {
    let src="kaam double lo n\n    wapas n * 2\nxs = [1, 2, 3]\nbolo xs phir badlo(double) phir sum\nbolo 1+2 |> double\nbolo 2 ** 3 ** 2\nbolo(-2 ** 2)\nbolo 2 ** -1";
    assert_eq!(run(src).unwrap(), "12\n6\n512\n-4\n0.5\n");
    assert!(run("bolo 2 phir").is_err());
}

