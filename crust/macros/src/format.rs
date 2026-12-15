use proc_macro::TokenStream;
use proc_macro2::{Group, Span, TokenStream as TokenStream2, TokenTree};
use quote::quote;
use std::iter::Peekable;
use std::str::Chars;
use syn::parse::{Parse, ParseStream};
use syn::{Expr, LitStr, Token};

// xformat!("...") becomes format!("...", args).
// xformat!("...")는 format!("...", 인자들)이 된다.
pub fn expand(input: TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as LitStr);

    return match parse(&input) {
        Ok((format_string, args)) => {
            quote! {
                ::std::format!(#format_string, #(#args),*)
            }
            .into()
        }

        Err(error) => {
            error.to_compile_error().into()
        }
    };
}

// xprintln!("...") becomes println!("...", args); the same goes for xprint!, xeprint!, xeprintln!.
// `printer` is the name of the standard macro that does the printing.
// xprintln!("...")는 println!("...", 인자들)이 된다. xprint!, xeprint!, xeprintln!도 같다.
// `printer`는 실제로 찍어 주는 표준 매크로의 이름이다.
pub fn expand_print(input: TokenStream, printer: &str) -> TokenStream {
    let input = syn::parse_macro_input!(input as LitStr);
    let printer = syn::Ident::new(printer, Span::call_site());

    return match parse(&input) {
        Ok((format_string, args)) => {
            quote! {
                ::std::#printer!(#format_string, #(#args),*)
            }
            .into()
        }

        Err(error) => {
            error.to_compile_error().into()
        }
    };
}

// What xwrite! takes: where to write, a comma, then the string.
// xwrite!가 받는 것: 어디에 쓸지, 쉼표, 그리고 문자열.
struct WriteInput {
    target: Expr,
    text: LitStr,
}

impl Parse for WriteInput {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let target: Expr = input.parse()?;
        input.parse::<Token![,]>()?;
        let text: LitStr = input.parse()?;

        return Ok(Self { target, text });
    }
}

// xwrite!(out, "...") writes straight into out, a Vec<u8> (bytes for the socket) or a String,
// with no string built in between. Writing to either of them never fails, so it unwraps.
// xwrite!(out, "...")는 out(소켓으로 보낼 Vec<u8>이나 String)에 바로 쓴다. 중간에 문자열을 따로 만들지 않는다.
// 둘 다 쓰기가 실패할 일이 없어서 unwrap 한다.
// (문법) use ... as _: 트레이트의 메서드(write_fmt)만 쓸 수 있게 들여오고 이름은 들이지 않는다.
// Vec<u8>은 io::Write, String은 fmt::Write를 구현하니 둘 다 들여오면 어느 쪽이든 맞는 것이 골라진다.
pub fn expand_write(input: TokenStream) -> TokenStream {
    return write_around(input, "", "");
}

// xwriteln!(out, "...") is xwrite! with "\n" put on the end, the same as the standard writeln!.
// xwriteln!(out, "...")은 끝에 "\n"을 붙여 주는 xwrite!다. 표준 writeln!과 같다.
pub fn expand_writeln(input: TokenStream) -> TokenStream {
    return write_around(input, "", "\n");
}

// xline!(out, "...") sends one whole line to a telnet client: "\r" in front and "\r\n" on the end.
// The "\r" brings the cursor back to the left edge first, so a line that comes in while the player
// sits at the "> " prompt writes over the prompt instead of running on after it.
// xline!(out, "...")은 텔넷 클라이언트에 한 줄을 보낸다. 앞에 "\r", 끝에 "\r\n"을 붙인다.
// 앞의 "\r"이 커서를 줄 맨 앞으로 돌려서, 프롬프트에서 기다리는 중에 온 줄이 프롬프트 뒤에 붙지 않고 덮어쓴다.
pub fn expand_line(input: TokenStream) -> TokenStream {
    return write_around(input, "\r", "\r\n");
}

// xprompt!(out, "> ") is xwrite! with "\r" put in front, so the prompt starts again from the left edge
// wherever the client's cursor was left.
// xprompt!(out, "> ")는 앞에 "\r"을 넣는 xwrite!다. 클라이언트 커서가 어디 있든 줄 맨 앞에서 프롬프트를 쓴다.
pub fn expand_prompt(input: TokenStream) -> TokenStream {
    return write_around(input, "\r", "");
}

// All of the above: the format string gets `start` put in front and `end` added after, then goes to write!.
// 위 넷의 공통 부분: 서식 문자열 앞에 start, 뒤에 end를 붙이고 write!로 넘긴다.
fn write_around(input: TokenStream, start: &str, end: &str) -> TokenStream {
    let input = syn::parse_macro_input!(input as WriteInput);
    let target = &input.target;

    return match parse(&input.text) {
        Ok((format_string, args)) => {
            let text = String::from(start) + &format_string.value() + end;
            let format_string = LitStr::new(&text, format_string.span());
            quote! {
                {
                    #[allow(unused_imports)]
                    use ::std::fmt::Write as _;
                    #[allow(unused_imports)]
                    use ::std::io::Write as _;
                    ::std::write!(#target, #format_string, #(#args),*).unwrap()
                }
            }
            .into()
        }

        Err(error) => {
            error.to_compile_error().into()
        }
    };
}

// Allow names, paths, field access, indexing and method calls, and any chain of them:
// name, i32::MAX, self.stats.hp, ROOMS[room].name, name.len().
// 이름, 경로, 필드 접근, 인덱스, 메서드 호출과 그것들을 이어 붙인 것만 허용한다.
// (문법) match 갈래마다 bool을 돌려준다. C의 switch에서 case마다 return 하는 것과 같다.
fn is_allowed(expr: &Expr) -> bool {
    return match expr {
        Expr::Path(path) => {
            path.attrs.is_empty()
                && path.qself.is_none()
        }

        Expr::Field(field) => {
            field.attrs.is_empty()
                && is_allowed(&field.base)
        }

        Expr::Index(index) => {
            index.attrs.is_empty()
                && is_allowed(&index.expr)
                && is_argument(&index.index)
        }

        Expr::MethodCall(call) => {
            call.attrs.is_empty()
                && is_allowed(&call.receiver)
                && call.args.iter().all(is_argument)
        }

        _ => { false }
    };
}

// What may go inside [] or a method's (): the same things, plus plain literals like 0 or ", ".
// [] 안이나 메서드 () 안에 올 수 있는 것: 위와 같은 것, 그리고 0이나 ", " 같은 리터럴.
fn is_argument(expr: &Expr) -> bool {
    return matches!(expr, Expr::Lit(_)) || is_allowed(expr);
}

// Read one placeholder up to its closing brace. Brackets and parens inside it nest, and text in
// quotes is skipped over, so "{exits.join(\"}\")}" comes out whole. None: it never closes.
// 플레이스홀더 하나를 닫는 중괄호까지 읽는다. 안쪽 괄호는 짝을 맞추고, 따옴표 안은 건너뛴다.
// None이면 끝까지 닫히지 않았다.
// (문법) Peekable<Chars>: 글자를 하나씩 꺼내면서 다음 글자를 미리 볼 수 있는 반복자. C의 char*와 peek 함수 묶음.
fn read_placeholder(chars: &mut Peekable<Chars>) -> Option<String> {
    let mut field = String::new();
    let mut depth = 0;
    let mut quoted = false;

    while let Some(ch) = chars.next() {
        if quoted {
            field.push(ch);

            if ch == '\\' {
                if let Some(next) = chars.next() {
                    field.push(next);
                }
            } else if ch == '"' {
                quoted = false;
            }

            continue;
        }

        match ch {
            '"' => { quoted = true; }
            '(' | '[' | '{' => { depth += 1; }
            ')' | ']' => { depth -= 1; }
            '}' if depth == 0 => { return Some(field); }
            '}' => { depth -= 1; }
            _ => {}
        }

        field.push(ch);
    }

    return None;
}

// Split "expression:spec" at the colon that starts the spec. The :: of a path (i32::MAX) and
// colons inside brackets or quotes are passed over.
// "식:서식"을 서식이 시작되는 콜론에서 가른다. 경로의 ::(i32::MAX)나 괄호, 따옴표 안의 콜론은 건너뛴다.
// (문법) 바이트로 훑어도 안전하다: ':' 같은 ASCII는 한글(UTF-8) 바이트와 절대 겹치지 않는다.
fn split_spec(field: &str) -> (&str, Option<&str>) {
    let bytes = field.as_bytes();
    let mut depth = 0;
    let mut quoted = false;
    let mut i = 0;

    while i < bytes.len() {
        let b = bytes[i];

        if quoted {
            if b == b'\\' {
                i += 1;
            } else if b == b'"' {
                quoted = false;
            }
        } else {
            match b {
                b'"' => { quoted = true; }
                b'(' | b'[' | b'{' => { depth += 1; }
                b')' | b']' | b'}' => { depth -= 1; }

                b':' if depth == 0 => {
                    if bytes.get(i + 1) == Some(&b':') {
                        i += 2;
                        continue;
                    }

                    return (field[..i].trim(), Some(&field[i + 1..]));
                }

                _ => {}
            }
        }

        i += 1;
    }

    return (field.trim(), None);
}

// Put every token of the expression on the string literal, so a mistake like {player.nmae} is
// marked on the string rather than on the whole macro call.
// 식의 토큰마다 문자열 리터럴의 위치를 달아 준다. {player.nmae} 같은 실수가 매크로 호출 전체가 아니라
// 문자열 위에 표시된다.
// (문법) TokenTree::Group: 괄호로 묶인 토큰 덩어리. 안쪽까지 다시 돌면서 바꿔야 한다(재귀).
fn respan(tokens: TokenStream2, span: Span) -> TokenStream2 {
    return tokens
        .into_iter()
        .map(|token| {
            return match token {
                TokenTree::Group(group) => {
                    let mut inner = Group::new(group.delimiter(), respan(group.stream(), span));
                    inner.set_span(span);
                    TokenTree::Group(inner)
                }

                mut other => {
                    other.set_span(span);
                    other
                }
            };
        })
        .collect();
}

// Convert extended placeholders into standard format arguments: hands back the plain format string
// ("{0} says {1}") and the expressions that go with it.
// 확장된 플레이스홀더를 표준 format! 인자로 변환한다. 보통 서식 문자열("{0} says {1}")과 거기에 들어갈 식들을 돌려준다.
fn parse(input: &LitStr) -> syn::Result<(LitStr, Vec<Expr>)> {
    let source = input.value();
    let mut chars = source.chars().peekable();

    let mut output = String::new();
    let mut args: Vec<Expr> = Vec::new();

    while let Some(ch) = chars.next() {
        match ch {
            '{' => {
                // Preserve escaped opening braces.
                if chars.peek() == Some(&'{') {
                    chars.next();
                    output.push_str("{{");
                    continue;
                }

                // Read the placeholder.
                let Some(field) = read_placeholder(&mut chars) else {
                    return Err(syn::Error::new(
                        input.span(),
                        "Unclosed format placeholder"
                    ));
                };

                // Separate the expression and format specifier.
                let (expression, spec) = split_spec(&field);

                // Parse and validate the expression.
                let invalid = |_| {
                    return syn::Error::new(
                        input.span(),
                        format!("Invalid format expression: {{{expression}}}")
                    );
                };
                let tokens = syn::parse_str::<TokenStream2>(expression).map_err(invalid)?;
                let expr = syn::parse2::<Expr>(respan(tokens, input.span())).map_err(invalid)?;

                if !is_allowed(&expr) {
                    return Err(syn::Error::new(
                        input.span(),
                        format!(
                            "Only names, paths, field access, indexing and method calls are allowed: {{{expression}}}"
                        )
                    ));
                }

                // Generate a positional format argument.
                output.push('{');
                output.push_str(&args.len().to_string());

                if let Some(spec) = spec {
                    if spec.contains('$') || spec.contains(".*") {
                        return Err(syn::Error::new(
                            input.span(),
                            "Dynamic format parameters are not supported"
                        ));
                    }

                    output.push(':');
                    output.push_str(spec);
                }

                output.push('}');
                args.push(expr);
            }

            '}' => {
                // Preserve escaped closing braces.
                if chars.peek() == Some(&'}') {
                    chars.next();
                    output.push_str("}}");
                    continue;
                }

                return Err(syn::Error::new(
                    input.span(),
                    "Unmatched closing brace"
                ));
            }

            _ => {
                output.push(ch);
            }
        }
    }

    // The actual formatting is left to Rust's format! or write!.
    // 실제 서식 처리는 Rust의 format!이나 write!에 맡긴다.
    let format_string = LitStr::new(&output, input.span());

    return Ok((format_string, args));
}
