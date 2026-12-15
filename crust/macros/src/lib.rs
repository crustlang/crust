use proc_macro::TokenStream;

mod format;

#[proc_macro]
pub fn xformat(input: TokenStream) -> TokenStream {
    return format::expand(input);
}

#[proc_macro]
pub fn xwrite(input: TokenStream) -> TokenStream {
    return format::expand_write(input);
}

#[proc_macro]
pub fn xwriteln(input: TokenStream) -> TokenStream {
    return format::expand_writeln(input);
}

#[proc_macro]
pub fn xline(input: TokenStream) -> TokenStream {
    return format::expand_line(input);
}

#[proc_macro]
pub fn xprompt(input: TokenStream) -> TokenStream {
    return format::expand_prompt(input);
}

// The print macros with xformat!'s placeholders: xprintln!("{token.line}: {text}").
// xformat!의 자리 표시를 쓰는 출력 매크로들: xprintln!("{token.line}: {text}").
#[proc_macro]
pub fn xprint(input: TokenStream) -> TokenStream {
    return format::expand_print(input, "print");
}

#[proc_macro]
pub fn xprintln(input: TokenStream) -> TokenStream {
    return format::expand_print(input, "println");
}

#[proc_macro]
pub fn xeprint(input: TokenStream) -> TokenStream {
    return format::expand_print(input, "eprint");
}

#[proc_macro]
pub fn xeprintln(input: TokenStream) -> TokenStream {
    return format::expand_print(input, "eprintln");
}
