// tests/it_test.rs — integration test (like Rust's tests/)
// Compile: g++ -std=c++17 -I../src -o test_it tests/it_test.rs

#include "../src/lib.rs"

#include <cassert>
#include <iostream>

using namespace crs;

void test_greeting() {
    String result = greeting("crs");
    assert(result == "Hello, crs!");
    std::cout << "  test_greeting ... ok" << std::endl;
}

void test_map() {
    Vec<int> v = {1, 2, 3};
    auto doubled = map(v, [](int x) { return x * 2; });
    assert(doubled.size() == 3);
    assert(doubled[0] == 2);
    assert(doubled[1] == 4);
    assert(doubled[2] == 6);
    std::cout << "  test_map ... ok" << std::endl;
}

void test_filter() {
    Vec<int> v = {1, 2, 3, 4, 5, 6};
    auto evens = filter(v, [](int x) { return x % 2 == 0; });
    assert(evens.size() == 3);
    std::cout << "  test_filter ... ok" << std::endl;
}

void test_sum() {
    Vec<int> v = {1, 2, 3, 4, 5};
    assert(sum(v) == 15);
    std::cout << "  test_sum ... ok" << std::endl;
}

void test_result_ok() {
    auto r = Result<int, String>::Ok(42);
    assert(r.is_ok());
    assert(!r.is_err());
    assert(r.unwrap() == 42);
    assert(r.unwrap_or(0) == 42);
    std::cout << "  test_result_ok ... ok" << std::endl;
}

void test_result_err() {
    auto r = Result<int, String>::Err(String("fail"));
    assert(r.is_err());
    assert(r.unwrap_or(-1) == -1);
    std::cout << "  test_result_err ... ok" << std::endl;
}

void test_option() {
    Option<int> some = 10;
    Option<int> none = std::nullopt;
    assert(some.has_value());
    assert(!none.has_value());
    assert(some.value_or(0) == 10);
    assert(none.value_or(0) == 0);
    std::cout << "  test_option ... ok" << std::endl;
}

int main() {
    std::cout << "running 7 tests" << std::endl;

    test_greeting();
    test_map();
    test_filter();
    test_sum();
    test_result_ok();
    test_result_err();
    test_option();

    std::cout << "\ntest result: ok. 7 passed; 0 failed; 0 measured" << std::endl;
    return 0;
}
