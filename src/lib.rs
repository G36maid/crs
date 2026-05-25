// lib.rs — library root (like Rust's src/lib.rs)
// This file defines the public API of the crate.

#ifndef CRS_LIB_RS
#define CRS_LIB_RS

#include <string>
#include <vector>
#include <optional>
#include <functional>
#include <numeric>
#include <algorithm>
#include <iostream>
#include <sstream>

namespace crs {

// Result<T, E> — Rust-style error handling
template<typename T, typename E>
class Result {
public:
    enum class Tag { Ok, Err };

    static Result Ok(T value) {
        Result r;
        r.tag_ = Tag::Ok;
        r.ok_val_ = std::move(value);
        return r;
    }

    static Result Err(E error) {
        Result r;
        r.tag_ = Tag::Err;
        r.err_val_ = std::move(error);
        return r;
    }

    bool is_ok() const { return tag_ == Tag::Ok; }
    bool is_err() const { return tag_ == Tag::Err; }

    const T& unwrap() const {
        if (tag_ != Tag::Ok) {
            std::cerr << "called unwrap() on an Err value" << std::endl;
            std::exit(1);
        }
        return ok_val_;
    }

    T unwrap_or(T default_val) const {
        return is_ok() ? ok_val_ : default_val;
    }

    const E& unwrap_err() const {
        if (tag_ != Tag::Err) {
            std::cerr << "called unwrap_err() on an Ok value" << std::endl;
            std::exit(1);
        }
        return err_val_;
    }

private:
    Tag tag_;
    T ok_val_;
    E err_val_;
};

// Option<T> — Rust-style optional
template<typename T>
using Option = std::optional<T>;

// Vec<T> — Rust-style vector
template<typename T>
using Vec = std::vector<T>;

// String — Rust-style string
using String = std::string;

// println! macro analog
template<typename... Args>
void println(const std::string& fmt, Args&&... args) {
    // Simple version — just print the format string
    // A real implementation would handle {} placeholders
    std::cout << fmt << std::endl;
}

// format! macro analog
inline String format(const String& s) { return s; }

// iter().map().collect() style
template<typename T, typename F>
auto map(const Vec<T>& v, F fn) -> Vec<decltype(fn(std::declval<T>()))> {
    Vec<decltype(fn(std::declval<T>()))> result;
    result.reserve(v.size());
    std::transform(v.begin(), v.end(), std::back_inserter(result), fn);
    return result;
}

// iter().filter().collect() style
template<typename T, typename F>
Vec<T> filter(const Vec<T>& v, F predicate) {
    Vec<T> result;
    std::copy_if(v.begin(), v.end(), std::back_inserter(result), predicate);
    return result;
}

// sum
template<typename T>
T sum(const Vec<T>& v) {
    return std::accumulate(v.begin(), v.end(), T{});
}

// fmt::Display analog
template<typename T>
String to_string(const T& val) {
    std::ostringstream oss;
    oss << val;
    return oss.str();
}

    String greeting(const String& name) {
        return "Hello, " + name + "!";
    }

} // namespace crs

#endif // CRS_LIB_RS
