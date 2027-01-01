#include "motion.hpp"
#include "crystal.hpp"
#include <array>
#include <cstdint>
#include <map>

namespace arcade {
// Single-stroke display alphabet on a 40 x 56 grid. Small terminals cap
// each trace. The SVG path length normalizes the light pass across glyphs.
string circuit(const string &text) {
    static const std::map<char, string> routes = {
        {'A', "M0 56V12L12 0H28L40 12V56M0 32H40"},
        {'B', "M0 0H30L40 10V18L30 28H0V0M0 28V56H30L40 46V38L30 28"},
        {'C', "M40 10L30 0H10L0 10V46L10 56H30L40 46"},
        {'D', "M0 0H26L40 14V42L26 56H0V0"},
        {'E', "M40 0H0V56H40M0 28H31"},
        {'F', "M40 0H0V56M0 28H31"},
        {'G', "M40 10L30 0H10L0 10V46L10 56H30L40 46V31H24"},
        {'H', "M0 0V56M0 28H40M40 0V56"},
        {'I', "M5 0H35M20 0V56M5 56H35"},
        {'J', "M40 0V45L29 56H11L0 45V36"},
        {'K', "M0 0V56M40 0L12 28H0M12 28L40 56"},
        {'L', "M0 0V46L10 56H40"},
        {'M', "M0 56V0L20 24L40 0V56"},
        {'N', "M0 56V0L40 56V0"},
        {'O', "M10 0H30L40 10V46L30 56H10L0 46V10L10 0"},
        {'P', "M0 56V0H30L40 10V21L30 31H0"},
        {'Q', "M10 0H30L40 10V46L30 56H10L0 46V10L10 0M25 41L40 56"},
        {'R', "M0 56V0H30L40 10V19L30 29H0M13 29L40 56"},
        {'S', "M40 9L31 0H10L0 10V18L10 28H30L40 38V46L30 56H9L0 47"},
        {'T', "M0 0H40M20 0V56"},
        {'U', "M0 0V46L10 56H30L40 46V0"},
        {'V', "M0 0V34L20 56L40 34V0"},
        {'W', "M0 0V56L20 34L40 56V0"},
        {'X', "M0 0L40 56M40 0L0 56"},
        {'Y', "M0 0V12L20 32V56M20 32L40 12V0"},
        {'Z', "M0 0H40L0 56H40"},
    };
    string result;
    int x = 0;
    for (char c : text) {
        if (c == ' ') {
            x += 28;
            continue;
        }
        const string &path = routes.at(c);
        result += "<g transform=\"translate(" + std::to_string(x) +
                  " 0)\"><path marker-start=\"url(#pin)\" marker-end=\"url(#pin)\" d=\"" +
                  path + "\"/><path class=\"current\" pathLength=\"100\" style=\"animation-delay:" +
                  std::to_string(x * 4) + "ms\" d=\"" + path + "\"/></g>";
        x += 56;
    }
    return result;
}

struct Cell {
    Point origin;
    uint32_t count;
};

string city(const uint32_t *counts, size_t n, unsigned offset) {
    if (!counts || n != 365 || offset > 6)
        throw std::invalid_argument("calendar");
    vector<Cell> cells;
    const auto maximum = *std::max_element(counts, counts + n);
    for (size_t i = 0; i < n; i++) {
        const double w = double((offset + i) / 7), d = double((offset + i) % 7);
        cells.push_back({{142 + w * 19 - d * 12, 148 + w * 1.6 + d * 12}, counts[i]});
    }
    std::stable_sort(cells.begin(), cells.end(),
                     [](Cell a, Cell b) { return a.origin.y < b.origin.y; });
    string base, towers;
    vector<Point> tops;
    for (const auto &cell : cells) {
        const auto [x, y] = cell.origin;
        auto roof = [](Point p, const string &color) {
            return "<path fill=\"" + color + "\" d=\"M" + p.xy() +
                   "l17.3 1.5-10.5 10.5-17.3-1.5Z\"/>";
        };
        base += roof(cell.origin, "#302e54");
        if (!cell.count)
            continue;
        double h = std::round(12 + 66 * std::sqrt(double(cell.count) / maximum));
        bool gold = cell.count == maximum;
        string top = gold ? "#ffce5e" : "#58f6d4";
        string edge = gold ? "#ae5737" : "#156875";
        string side = gold ? "#69354b" : "#263b6e";
        Point left{x - 10.5, y + 10.5 - h}, mid{x + 6.8, y + 12 - h};
        towers += "<path fill=\"" + edge + "\" d=\"M" + left.xy() + "l17.3 1.5v" + number(h) +
                  "l-17.3-1.5Z\"/>";
        towers += "<path fill=\"" + side + "\" d=\"M" + mid.xy() + "l10.5-10.5v" + number(h) +
                  "l-10.5 10.5Z\"/>";
        for (int j = 6; j < h - 1; j += 9) {
            towers += "<path stroke=\"" + top + "\" stroke-width=\"2\" d=\"M" +
                      Point{left.x + 3, left.y + j}.xy() + "l11 1\"/>";
        }
        towers += roof({x, y - h}, top);
        tops.push_back({x + 3.4, y + 6.6 - h});
    }
    // Keep the highest roof among neighboring towers and split long gaps.
    std::sort(tops.begin(), tops.end(), [](Point a, Point b) { return a.x < b.x; });
    vector<Point> route, stops;
    auto ground = [](double x) { return Point{x, 202 + (x - 94) * 1.6 / 19}; };
    for (Point p : tops) {
        if (route.empty() || p.x - route.back().x > 66)
            route.push_back(p);
        else if (p.y < route.back().y)
            route.back() = p;
    }
    if (route.empty() || route.front().x > 150)
        route.insert(route.begin(), ground(92));
    if (route.back().x < 1015)
        route.push_back(ground(1060));
    for (Point p : route) {
        if (!stops.empty()) {
            double x = stops.back().x;
            int jumps = int(std::ceil((p.x - x) / 200));
            for (int i = 1; i < jumps; i++)
                stops.push_back(ground(x + (p.x - x) * i / jumps));
        }
        stops.push_back(p);
    }
    return base + towers + patrol(stops, 1.23, 32, 1.1);
}
} // namespace arcade

// Borrowed until the next call on this thread. Never unwind through Rust.
template <class F> const char *render(F fn) noexcept {
    try {
        thread_local std::string result;
        result = fn();
        return result.c_str();
    } catch (...) {
        return nullptr;
    }
}
extern "C" const char *arcade_text(const char *value) noexcept {
    return render([&] { return arcade::circuit(value); });
}
extern "C" const char *arcade_crystal() noexcept {
    return render([] { return arcade::crystal(); });
}
extern "C" const char *arcade_player(const char *id) noexcept {
    return render([&] { return arcade::choreography(id); });
}
extern "C" const char *arcade_forecast(const arcade::Point *stops, size_t count,
                                      double interval, double tail) noexcept {
    return render([&] { return arcade::forecast(stops, count, interval, tail); });
}
extern "C" const char *arcade_city(const uint32_t *counts, size_t n, unsigned offset) noexcept {
    return render([&] { return arcade::city(counts, n, offset); });
}
extern "C" const char *arcade_islands(const arcade::Point *stops, size_t n, int narrow) noexcept {
    return render([&] {
        return arcade::patrol({stops, stops + n}, narrow ? 1.27 : 1.53, narrow ? 18 : 42,
                              narrow ? 1.15 : 1.18);
    });
}
