#ifndef CRS_LIB_RS
#define CRS_LIB_RS

// ── C++23 standard headers replace hand-rolled Rust analogues ──
#include <algorithm>
#include <concepts>
#include <expected>
#include <format>
#include <functional>
#include <iostream>
#include <numeric>
#include <optional>
#include <ranges>
#include <source_location>
#include <span>
#include <string>
#include <string_view>
#include <vector>

namespace crs {

// ── Type aliases (Rust naming) ──
template<typename T>
using Vec = std::vector<T>;

using String = std::string;

template<typename T>
using Option = std::optional<T>;

template<typename T, typename E>
using Result = std::expected<T, E>;

// ── Concepts (Rust trait bounds) ──
template<typename T>
concept Numeric = std::integral<T> || std::floating_point<T>;

template<typename F, typename T>
concept Mapper = std::invocable<F, T>;

template<typename F, typename T>
concept Predicate = std::predicate<F, T>;

// ── panic! — terminate with source location ──
[[noreturn]] inline void panic(
    std::string_view msg,
    std::source_location loc = std::source_location::current()
) {
    std::cerr << std::format("thread 'main' panicked at {}:{}\n  {}\n",
        loc.file_name(), loc.line(), msg);
    std::exit(101);
}

// ── println! — std::format based, real {} placeholder support ──
template<typename... Args>
void println(std::format_string<Args...> fmt, Args&&... args) {
    std::cout << std::format(fmt, std::forward<Args>(args)...) << '\n';
}

// ── eprintln! ──
template<typename... Args>
void eprintln(std::format_string<Args...> fmt, Args&&... args) {
    std::cerr << std::format(fmt, std::forward<Args>(args)...) << '\n';
}

// ── format! ──
template<typename... Args>
String format(std::format_string<Args...> fmt, Args&&... args) {
    return std::format(fmt, std::forward<Args>(args)...);
}

// ── dbg! — Rust-style debug print, returns the value ──
template<typename T>
T dbg(const T& val, std::source_location loc = std::source_location::current()) {
    std::cerr << std::format("[{}:{}] = {}\n", loc.file_name(), loc.line(), val);
    return val;
}

// ── iter().map().collect() via std::ranges ──
template<std::ranges::range R, Mapper<std::ranges::range_reference_t<R>> F>
auto map(R&& range, F fn) {
    using Elem = std::ranges::range_reference_t<R>;
    using Out = std::invoke_result_t<F, Elem>;
    Vec<Out> result;
    result.reserve(std::ranges::size(range));
    std::ranges::transform(std::forward<R>(range), std::back_inserter(result), fn);
    return result;
}

// ── iter().filter().collect() via std::ranges ──
template<std::ranges::range R, Predicate<std::ranges::range_reference_t<R>> F>
auto filter(R&& range, F pred) {
    using Elem = std::ranges::range_value_t<R>;
    Vec<Elem> result;
    std::ranges::copy_if(std::forward<R>(range), std::back_inserter(result), pred);
    return result;
}

// ── iter().sum() ──
template<std::ranges::range R>
requires Numeric<std::ranges::range_value_t<R>>
auto sum(R&& range) -> std::ranges::range_value_t<R> {
    using T = std::ranges::range_value_t<R>;
    return std::accumulate(std::ranges::begin(range), std::ranges::end(range), T{});
}

// ── iter().enumerate() ──
template<std::ranges::range R>
auto enumerate(R&& range) {
    return std::views::zip(std::views::iota(0uz), std::forward<R>(range));
}

// ── to_string — uses std::format ──
template<typename T>
String to_string(const T& val) {
    return std::format("{}", val);
}

// ── pub fn greeting ──
String greeting(std::string_view name) {
    return std::format("Hello, {}!", name);
}

} // namespace crs

#endif // CRS_LIB_RS
