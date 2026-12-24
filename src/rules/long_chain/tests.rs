use crate::rules::Rule;
use crate::rules::test_support::{
    assert_all_reported, assert_none_reported, in_function, reported_lines, reported_lines_with_max,
};

#[test]
fn reports_long_method_chains() {
    assert_all_reported(
        Rule::LongMethodChain,
        &[
            "x.a().b().c().d().e().f().g();",
            "x.a()?.b().await.c().field.d().e().f().g();",
            "(x.a().b().c()).d().e().f().g();",
            "wrap(x.a().b().c().d().e().f().g());",
            "x.map(|y| y.a().b().c().d().e().f().g());",
            "println!(\"{}\", x.a().b().c().d().e().f().g());",
        ],
    );
}

#[test]
fn leaves_short_repeated_and_separate_method_chains_alone() {
    assert_none_reported(
        Rule::LongMethodChain,
        &[
            "x.a().b().c().d().e().f();",
            "command.arg(1).arg(2).arg(3).arg(4).arg(5).arg(6).arg(7).status();",
            "let first = x.a().b().c().d(); let second = first.e().f().g();",
            "x.a().b().c().d(y.e().f().g());",
            "x.a.b.c.d.e.f.g.h;",
        ],
    );
}

#[test]
fn reports_chains_of_many_closures() {
    assert_all_reported(
        Rule::LongClosureChain,
        &[
            "x.map(|a| a).filter(|b| b).map(|c| c).any(|d| d);",
            "x.map(|a| a).b().map(|b| b).map(|c| c).map(|d| d);",
        ],
    );
}

#[test]
fn leaves_chains_with_few_closures_alone() {
    assert_none_reported(
        Rule::LongClosureChain,
        &[
            "x.map(|a| a).filter(|b| b).any(|c| c);",
            "x.map(f).filter(g).map(h).any(k);",
            "x.map(|a| a.map(|b| b).map(|c| c)).map(|d| d);",
        ],
    );
}

#[test]
fn a_chain_is_reported_once_where_it_starts() {
    let text = in_function(&["let y = x", ".a().b().c().d()", ".e().f().g().h();"]);
    assert_eq!(reported_lines(Rule::LongMethodChain, &text), [1]);
}

#[test]
fn the_threshold_counts_links() {
    let text = in_function(&["x.a().b();", "x.a().b().c();"]);
    assert_eq!(reported_lines_with_max(Rule::LongMethodChain, &text, 2), [2]);
}
