//! Deterministic fuzz tests for the text readers. No new dependencies: a tiny xorshift
//! generator builds LaTeX-like soup from a token list that favours the tricky pieces.

use shipout::strip::strip_comments;
use shipout::tex::{calls, code_part, each_code_line, group};

const TOKENS: &[&str] = &[
    "%",
    "\\",
    "\\%",
    "\\\\",
    "{",
    "}",
    "[",
    "]",
    "\n",
    "\r\n",
    " ",
    "a",
    "é",
    "日",
    "\\input",
    "\\include",
    "\\verb",
    "|",
    "\\begin{verbatim}",
    "\\end{verbatim}",
    "\\begin{comment}",
    "\\end{comment}",
    "\\begin{lstlisting}",
    "\\end{lstlisting}",
    "\\input{x}",
    "% c\n",
];

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        usize::try_from(self.next() % u64::try_from(n).unwrap()).unwrap()
    }
    fn soup(&mut self) -> String {
        let n = self.below(40);
        (0..n).map(|_| TOKENS[self.below(TOKENS.len())]).collect()
    }
}

#[test]
fn readers_never_panic_and_spans_are_valid() {
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    for _ in 0..20_000 {
        let t = rng.soup();
        for name in ["\\input", "\\include", "\\includegraphics"] {
            for c in calls(&t, name) {
                assert!(t.get(c.span.clone()).is_some(), "bad span in {t:?}");
                assert!(c.line >= 1);
            }
        }
        for i in 0..=t.len() {
            if t.is_char_boundary(i)
                && let Some(r) = group(&t, i)
            {
                assert!(t.get(r).is_some(), "bad group in {t:?}");
            }
        }
        each_code_line(&t, |_, offset, code| {
            assert!(t[offset..].starts_with(code));
        });
        assert!(t.starts_with(code_part(&t)));
    }
}

#[test]
fn strip_is_idempotent_and_never_longer() {
    let mut rng = Rng(0x1234_5678_9abc_def1);
    for _ in 0..20_000 {
        let t = rng.soup();
        let once = strip_comments(&t);
        assert!(once.len() <= t.len() + 1, "grew: {t:?} -> {once:?}");
        assert_eq!(strip_comments(&once), once, "not idempotent for {t:?}");
    }
}

#[test]
fn verbatim_on_one_line_does_not_swallow_the_rest() {
    let t = "\\begin{verbatim}x\\end{verbatim}\nsecret % note\n";
    assert_eq!(
        strip_comments(t),
        "\\begin{verbatim}x\\end{verbatim}\nsecret%\n"
    );
}
