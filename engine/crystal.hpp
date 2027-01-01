#pragma once
#include "motion.hpp"
#include <array>

namespace arcade {

// Project the glass shell and its metal core before publication. An SVG
// viewer only needs to interpolate corresponding vertices, with no WebGL.
inline string crystal() {
    using Face = std::array<int, 4>;
    // Outward winding is needed for the core's back-face test.
    constexpr Face faces[] = {{0,2,3,1}, {4,5,7,6}, {0,4,6,2},
                              {1,3,7,5}, {0,1,5,4}, {2,6,7,3}};
    constexpr int frames = 80;
    constexpr double tau = 6.283185307179586;
    string glass, metal;
    for (bool inner : {false, true}) {
        for (auto face : faces) {
            string first, points, visibility, start;
            for (int i = 0; i <= frames; ++i) {
                const double t = tau * (i % frames) / frames;
                const double angle = .62 + t;
                const double pitch = .46 + .17 * std::sin(t);
                const double radius = inner ? 20 : 42;
                std::array<Point, 4> polygon{};
                string corners;
                for (int j = 0; j < 4; ++j) {
                    const int k = face[j];
                    const double x = k & 1 ? radius : -radius;
                    const double y = k & 2 ? radius : -radius;
                    const double z = k & 4 ? radius : -radius;
                    const double u = x * std::cos(angle) + z * std::sin(angle);
                    const double v = z * std::cos(angle) - x * std::sin(angle);
                    const double depth = v * std::cos(pitch) + y * std::sin(pitch);
                    const double zoom = 390.0 / (390.0 - depth);
                    polygon[j] = {u * zoom, (y * std::cos(pitch) - v * std::sin(pitch)) * zoom};
                    if (j) corners += " ";
                    corners += polygon[j].xy();
                }
                const auto &[a,b,c,d] = polygon;
                const double normal = (b.x-a.x)*(c.y-a.y) - (b.y-a.y)*(c.x-a.x);
                const string alpha = inner ? (normal > 0 ? "1" : "0") :
                                     (normal > 0 ? ".78" : ".27");
                if (i == 0) {
                    first = corners;
                    start = alpha;
                } else {
                    points += ";";
                    visibility += ";";
                }
                points += corners;
                visibility += alpha;
            }
            const string clock = " dur=\"26s\" repeatCount=\"indefinite\"";
            string layer = "<polygon points=\"" + first + "\" opacity=\"" + start + "\">"
                "<animate attributeName=\"points\"" + clock + " values=\"" + points + "\"/>"
                "<animate attributeName=\"opacity\"" + clock + " values=\"" + visibility +
                "\"/></polygon>";
            (inner ? metal : glass) += layer;
        }
    }
    return R"svg(<defs>
<linearGradient id="prism" x2=".68" y2="1">
<stop stop-color="#d3fff7" stop-opacity=".5"/><stop offset=".38" stop-color="#43cdb9" stop-opacity=".11"/>
<stop offset=".57" stop-color="#368eae" stop-opacity=".06"/><stop offset=".95" stop-color="#e5ffe7" stop-opacity=".34"/>
</linearGradient>
<linearGradient id="alloy" x1=".15" x2=".88" y2="1">
<stop stop-color="#fff6c9"/><stop offset=".32" stop-color="#f5b660"/><stop offset=".66" stop-color="#824a23"/><stop offset="1" stop-color="#ffe8a0"/>
</linearGradient>
<radialGradient id="bloom"><stop stop-color="#56d4d0" stop-opacity=".26"/><stop offset="1" stop-color="#45c7d4" stop-opacity="0"/></radialGradient>
</defs><circle r="112" fill="url(#bloom)"/>
<g stroke-linejoin="round"><g fill="url(#alloy)" stroke="#ffe1a1" stroke-width="1.2">)svg" +
        metal + R"svg(</g><g fill="url(#prism)" stroke="#89f4e6" stroke-width="1.7">)svg" +
        glass + "</g></g>";
}
} // namespace arcade
