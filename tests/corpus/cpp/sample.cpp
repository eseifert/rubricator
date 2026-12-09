// A sample that tries the corners of C++.
#include <vector>
#include <string_view>

namespace app::detail {

template <typename T, std::size_t N = 4>
concept Small = sizeof(T) <= N;

class Widget final : public Base, private Mixin {
public:
    explicit Widget(int x) noexcept : x_{x} {}
    virtual ~Widget() override = default;
    [[nodiscard]] constexpr auto value() const -> int { return x_; }
    static inline thread_local int count = 0;
    friend bool operator==(const Widget&, const Widget&) = default;
private:
    int x_;
};

auto lambda = [&, x = 1](auto&& y) mutable { return x + y; };
using namespace std::literals;
auto s = "text"s, r = R"raw(no \escapes " here)raw", u = u8"utf8";
char32_t c = U'\U0001F600';
long long big = 1'000'000LL;
float f = 0x1.8p3f;

template <class... Ts>
void print(Ts&&... args) {
    (std::cout << ... << args);
    if constexpr (sizeof...(Ts) > 0) { co_return; }
    try { throw std::runtime_error("x"); } catch (const std::exception& e) { }
    auto p = std::make_unique<Widget>(42);
    static_assert(Small<int>, "small");
    delete nullptr;
}

}  // namespace app::detail
