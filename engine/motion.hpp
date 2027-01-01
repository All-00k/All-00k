#pragma once
#include <algorithm>
#include <cmath>
#include <utility>
#include <stdexcept>
#include <string>
#include <vector>

namespace arcade {
using std::string;
using std::vector;

inline string number(double value) {
    string s = std::to_string(value);
    if (s.find('.') != string::npos) {
        s.erase(s.find_last_not_of('0') + 1);
        if (s.back() == '.')
            s.pop_back();
    }
    return s == "-0" ? "0" : s;
}

struct Point {
    double x, y;
    string xy() const {
        auto tenth = [](double n) { return number(std::floor(n * 10 + .5) / 10); };
        return tenth(x) + " " + tenth(y);
    }
};

enum Motion { wait, walk, jump, strike };
struct Step {
    Motion action;
    double seconds;
    Point end{};
    double height = 0;
};

using Route = vector<Step>;
using Track = vector<std::pair<double, string>>;
constexpr double landing_hold = .082;

// Both halves of a jump share gravity, including jumps to a higher ledge.
inline Point parabola(Point from, Point to, double height, double t) {
    const double peak = std::min(from.y, to.y) - height;
    const double a = std::sqrt(from.y - peak), b = std::sqrt(to.y - peak);
    const double offset = (a + b) * t - a;
    return {from.x + (to.x - from.x) * t, peak + offset * offset};
}

inline string animate(const Track &track, double period, const string &type) {
    const bool opacity = type == "opacity";
    string times, values;
    for (const auto &[at, v] : track) {
        if (!times.empty()) {
            times += ';';
            values += ';';
        }
        times += number(at / period);
        values += v;
    }
    string tag = opacity ? "<animate attributeName=\"opacity\""
                         : "<animateTransform attributeName=\"transform\" type=\"" + type + "\"";
    if (type != "translate")
        tag += " calcMode=\"discrete\"";
    return tag + " values=\"" + values + "\" keyTimes=\"" + times + "\" dur=\"" + number(period) +
           "s\" repeatCount=\"indefinite\"/>";
}

inline string player(Point start, const Route &route, double scale) {
    double clock = 0;
    Point p = start;
    Track positions, poses, turns;
    int facing = 1;
    for (const Step &s : route)
        if (s.action == walk || s.action == jump) {
            facing = s.end.x < start.x ? -1 : 1;
            break;
        }
    auto pose = [&](const string &id, double duration) {
        if (poses.empty() || poses.back().second != id)
            poses.emplace_back(clock, id);
        clock += duration;
    };
    auto point = [&](double time, Point q) {
        if (!positions.empty() && std::abs(positions.back().first - time) < 1e-6)
            positions.pop_back();
        positions.emplace_back(time, q.xy());
    };
    for (const auto &[action, dt, end, h] : route) {
        int dir = facing;
        if ((action == jump || action == walk) && end.x != p.x)
            dir = end.x < p.x ? -1 : 1;
        if (turns.empty() || dir != facing)
            turns.emplace_back(clock, dir == 1 ? "1 1" : "-1 1");
        facing = dir;
        point(clock, p);
        switch (action) {
        case wait:
            pose("stand", dt * .55);
            pose("breathe", dt * .45);
            break;
        case strike:
            pose("swing", dt * .35);
            pose("slash", dt * .34);
            pose("recover", dt * .31);
            break;
        case walk: {
            int frames = std::max(2, int(std::round(dt / .098)));
            for (int j = 0; j < frames; j++)
                pose(j % 2 ? "step" : "run", dt / frames);
            p.x = end.x;
            break;
        }
        case jump: {
            pose("ready", .073);
            point(clock, p);
            double flight = dt - (.073 + landing_hold);
            for (int i = 1; i <= 24; i++)
                point(clock + flight * i / 24, parabola(p, end, h, i / 24.));
            pose("rise", flight * .34);
            pose("float", flight * .32);
            pose("fall", flight * .34);
            pose("land", landing_hold);
            p = end;
            break;
        }
        }
        point(clock, p);
    }
    if (p.xy() != start.xy() || turns.empty())
        throw std::logic_error("open route");
    string scaleTag = "scale(" + number(scale) + ")";
    string origin = "translate(" + start.xy() + ")";
    string out = "<g data-actor=\"pirate\"><g class=\"still-player\" transform=\"" + origin + " " +
                 scaleTag + "\"><use href=\"#pose-stand\"/></g>";
    out += "<g class=\"motion\" transform=\"" + origin + "\">" +
           animate(positions, clock, "translate");
    out +=
        "<g transform=\"" + scaleTag + "\"><g transform=\"scale(" + turns.front().second + ")\">";
    if (turns.size() > 1)
        out += animate(turns, clock, "scale");
    // Store transitions only. All layers use the same timeline, so a pose never drifts.
    vector<string> seen;
    for (const auto &event : poses) {
        const string &id = event.second;
        if (std::find(seen.begin(), seen.end(), id) != seen.end())
            continue;
        seen.push_back(id);
        Track visible;
        for (const auto &[at, name] : poses) {
            string v = id == name ? "1" : "0";
            if (visible.empty() || visible.back().second != v)
                visible.emplace_back(at, v);
        }
        out += "<g opacity=\"" + visible.front().second + "\">" +
               animate(visible, clock, "opacity") + "<use href=\"#pose-" + id + "\"/></g>";
    }
    return out + "</g></g></g></g>";
}

inline string patrol(const vector<Point> &stops, double scale, double height, double pace) {
    if (stops.empty())
        return "";
    Route route = {{wait, .32}};
    auto visit = [&](Point p) {
        route.push_back({jump, .76 * pace, p, height});
        route.push_back({wait, .26 * pace});
    };
    for (size_t i = 1; i < stops.size(); i++)
        visit(stops[i]);
    for (size_t i = stops.size() - 1; i > 0; i--)
        visit(stops[i - 1]);
    return player(stops.front(), route, scale);
}

// The map visits each stop once. Split the first stop's idle time over
// the loop boundary so the last landing also gets a full forecast update.
inline string forecast(const Point *stops, size_t count, double interval, double tail) {
    constexpr double leap = .8 + landing_hold;
    if (!stops || count < 2 || tail <= landing_hold || interval <= tail + leap)
        throw std::invalid_argument("invalid forecast route");
    Route route;
    for (size_t i = 0; i < count; ++i) {
        const Point next = stops[(i + 1) % count];
        const double rest = interval - leap - (i == 0 ? tail - landing_hold : 0);
        route.push_back({wait, rest});
        // Leave enough headroom above the northern neighbourhoods.
        const double height = std::min(48., std::min(stops[i].y, next.y) - 75.);
        route.push_back({jump, leap, next, height});
    }
    route.push_back({wait, tail - landing_hold});
    return player(stops[0], route, 2.05);
}

inline string choreography(const string &id) {
    if (id == "form")
        return player({59, 175},
                      {{wait, 1.32},
                       {jump, .92, {59, 175}, 61},
                       {wait, 4.6},
                       {jump, .92, {59, 175}, 61},
                       {wait, 4.24}},
                      2.12);
    if (id == "jump")
        return player({44, 177},
                      {{wait, .2},
                       {walk, .35, {84, 0}},
                       {jump, .83, {128, 145}, 30},
                       {walk, .28, {157, 0}},
                       {strike, .34},
                       {jump, .72, {221, 145}, 39},
                       {jump, .75, {319, 139}, 34},
                       {jump, .65, {381, 112}, 27},
                       {jump, .66, {438, 131}, 26},
                       {jump, .85, {517, 177}, 30},
                       {walk, .33, {550, 0}},
                       {wait, .34},
                       {walk, .43, {499, 0}},
                       {jump, .82, {438, 131}, 26},
                       {jump, .68, {381, 112}, 26},
                       {jump, .68, {319, 139}, 26},
                       {jump, .86, {216, 145}, 35},
                       {jump, .81, {125, 145}, 44},
                       {jump, .82, {68, 177}, 28},
                       {walk, .26, {44, 0}}},
                      1.32);
    // On the title screen the feet are planted. Let the shoulders breathe
    // and rotate the sword about the wrist on a longer independent cycle.
    if (id == "delhi")
        return R"svg(<g data-actor="pirate" transform="scale(6.7)">
<ellipse rx="11" ry="2.85" fill="#090e2c" opacity=".36"/>
<use href="#p-boot" x="-7" y="-5"/><use href="#p-boot" x="2" y="-5"/>
<g class="breathe"><use href="#p-coat" x="0" y="-12"/>
<use href="#p-head" y="-29"/><use href="#p-fist" x="-10" y="-11"/>
<g transform="translate(6 -13)"><g class="wrist"><use href="#p-blade"/></g></g>
</g></g>)svg";
    throw std::invalid_argument("unknown route");
}
} // namespace arcade
