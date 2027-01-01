// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 Torgeir Børresen <tb@starkad.no>
//
// Reference-vector generator for polygon operations on random overlapping polygons, using
// the C++ reference implementation (google/s2geometry) as the oracle. Emits CSV that
// core/tests/cpp_polygon_ops_diff.rs diffs the Rust implementation against. Deterministic
// (fixed seed). See tools/refgen-cpp/README.md.
//
// Every vertex is the centre of a leaf cell and is written as that cell's id, so that both
// sides start from the same bits. Vertices are ';'-separated, loops '/'-separated.

#include <cmath>
#include <cstdint>
#include <cstdio>
#include <memory>
#include <random>
#include <set>
#include <string>
#include <utility>
#include <vector>

#include "s2/s2cell_id.h"
#include "s2/s2latlng.h"
#include "s2/s2loop.h"
#include "s2/s2polygon.h"
#include "s2/s2shapeutil_shape_edge_id.h"
#include "s2/s2shapeutil_visit_crossing_edge_pairs.h"

namespace {

constexpr int kRows = 1000;
constexpr int kNestingRows = 400;

std::mt19937_64 rng(0x504F4C59ULL);  // "POLY"

// Uniform in [lo, hi). Written out because std::uniform_real_distribution differs between
// standard libraries.
double Uniform(double lo, double hi) {
  return lo + (hi - lo) * static_cast<double>(rng() >> 11) * 0x1p-53;
}

S2Point Vertex(double lat, double lng) {
  return S2CellId(S2LatLng::FromDegrees(lat, lng)).ToPoint();
}

// A star-shaped loop around (lat, lng), all radii within 30% of `radius` (degrees).
std::vector<S2Point> Ring(double lat, double lng, double radius, int n) {
  double phase = Uniform(0, 2 * M_PI);
  std::vector<S2Point> v;
  for (int i = 0; i < n; ++i) {
    double a = 2 * M_PI * i / n;
    double r = radius * (1 + 0.3 * std::sin(5 * a + phase));
    v.push_back(Vertex(lat + r * std::sin(a), lng + r * std::cos(a)));
  }
  return v;
}

using Loops = std::vector<std::vector<S2Point>>;

// One ring; every fourth polygon also gets a hole, and every fourth a second shell.
Loops RandLoops(double lat, double lng, double radius) {
  Loops loops = {Ring(lat, lng, radius, 3 + static_cast<int>(rng() % 40))};
  switch (rng() % 4) {
    case 0:
      loops.push_back(Ring(lat, lng, 0.25 * radius, 3 + static_cast<int>(rng() % 10)));
      break;
    case 1:
      loops.push_back(
          Ring(lat, lng + 2.8 * radius, radius, 3 + static_cast<int>(rng() % 20)));
      break;
    default:
      break;
  }
  return loops;
}

// Null if the loops do not make a valid polygon.
std::unique_ptr<S2Polygon> Build(const Loops& loops) {
  std::vector<std::unique_ptr<S2Loop>> v;
  for (const auto& l : loops) {
    v.push_back(std::make_unique<S2Loop>(l, S2Debug::DISABLE));
    if (!v.back()->IsValid()) return nullptr;
  }
  auto p = std::make_unique<S2Polygon>();
  p->set_s2debug_override(S2Debug::DISABLE);
  p->InitNested(std::move(v));
  return p->IsValid() ? std::move(p) : nullptr;
}

void PrintLoops(const Loops& loops) {
  for (size_t i = 0; i < loops.size(); ++i) {
    for (size_t j = 0; j < loops[i].size(); ++j) {
      std::printf("%s%016llx", j > 0 ? ";" : i > 0 ? "/" : "",
                  static_cast<unsigned long long>(S2CellId(loops[i][j]).id()));
    }
  }
}

void PrintResult(const S2Polygon& p) {
  std::printf(",%d;%d;%.17g", p.num_loops(), p.num_vertices(), p.GetArea());
}

// A square around (lat, lng), counterclockwise, with sides of 2 * `half` degrees.
std::vector<S2Point> Square(double lat, double lng, double half) {
  return {Vertex(lat - half, lng - half), Vertex(lat - half, lng + half),
          Vertex(lat + half, lng + half), Vertex(lat + half, lng - half)};
}

// Adds a square and up to `levels` levels of squares inside it, at most two in each. Some squares
// share a corner with the one around them.
void AddNested(double lat, double lng, double half, int levels, Loops* loops) {
  size_t outer = loops->size();
  loops->push_back(Square(lat, lng, half));
  if (levels == 0) return;
  int children = static_cast<int>(rng() % 3);
  for (int i = 0; i < children; ++i) {
    double offset = (i == 0 ? -0.45 : 0.45) * half;
    size_t child = loops->size();
    AddNested(lat + offset, lng + offset, half * Uniform(0.2, 0.4), levels - 1, loops);
    if (rng() % 4 == 0) (*loops)[child][2 * i] = (*loops)[outer][2 * i];
  }
}

// One to four outer squares with others inside, in random order. A quarter of the polygons also
// get one to three empty loops.
Loops RandNestedLoops() {
  Loops loops;
  int shells = 1 + static_cast<int>(rng() % 4);
  for (int i = 0; i < shells; ++i) {
    AddNested(Uniform(-2, 2), -30 + 20 * i + Uniform(-2, 2), Uniform(2, 7),
              static_cast<int>(rng() % 4), &loops);
  }
  if (rng() % 4 == 0) loops.resize(loops.size() + 1 + rng() % 3);
  for (size_t i = loops.size() - 1; i > 0; --i) std::swap(loops[i], loops[rng() % (i + 1)]);
  return loops;
}

std::unique_ptr<S2Loop> NewLoop(const std::vector<S2Point>& v) {
  return std::make_unique<S2Loop>(v.empty() ? S2Loop::kEmpty() : v, S2Debug::DISABLE);
}

std::unique_ptr<S2Polygon> NewPolygon() {
  auto p = std::make_unique<S2Polygon>();
  p->set_s2debug_override(S2Debug::DISABLE);
  return p;
}

// Prints `position:depth:parent:last_descendant` of each loop, where the position is the loop's
// index in `loops`. No two loops have the same vertices.
void PrintNesting(const S2Polygon& p, const Loops& loops) {
  std::printf(",");
  for (int i = 0; i < p.num_loops(); ++i) {
    std::set<S2Point> v;
    for (int j = 0; j < p.loop(i)->num_vertices(); ++j) v.insert(p.loop(i)->vertex(j));
    size_t position = 0;
    while (std::set<S2Point>(loops[position].begin(), loops[position].end()) != v) ++position;
    std::printf("%s%zu:%d:%d:%d", i > 0 ? ";" : "", position, p.loop(i)->depth(), p.GetParent(i),
                p.GetLastDescendant(i));
  }
}

void PrintNestingRows() {
  std::printf("# POLYGON_NESTING\n");
  for (int row = 0; row < kNestingRows;) {
    Loops loops = RandNestedLoops();
    std::vector<std::unique_ptr<S2Loop>> nested;
    for (const auto& l : loops) nested.push_back(NewLoop(l));
    auto p = NewPolygon();
    p->InitNested(std::move(nested));
    if (!p->IsValid()) continue;
    ++row;

    for (size_t i = 0; i < loops.size(); ++i) {
      if (i > 0) std::printf("/");
      if (loops[i].empty()) std::printf("empty");
      PrintLoops({loops[i]});
    }
    PrintNesting(*p, loops);

    // The same loops with the holes clockwise.
    std::set<std::set<S2Point>> holes;
    for (int i = 0; i < p->num_loops(); ++i) {
      const S2Loop& l = *p->loop(i);
      if (!l.is_hole()) continue;
      std::set<S2Point> v;
      for (int j = 0; j < l.num_vertices(); ++j) v.insert(l.vertex(j));
      holes.insert(v);
    }
    std::vector<std::unique_ptr<S2Loop>> oriented;
    for (const auto& l : loops) {
      oriented.push_back(NewLoop(l));
      if (holes.count(std::set<S2Point>(l.begin(), l.end())) > 0) oriented.back()->Invert();
    }
    auto q = NewPolygon();
    q->InitOriented(std::move(oriented));
    PrintNesting(*q, loops);

    p->Invert();
    PrintNesting(*p, loops);
    std::printf("\n");
  }
}

}  // namespace

int main() {
  std::printf("# Generated by tools/refgen-cpp/generate_polygon_ops (oracle: "
              "google/s2geometry). Do not edit by hand.\n");
  std::printf("# POLYGON_OPS\n");
  for (int row = 0; row < kRows;) {
    double radius = std::exp(Uniform(std::log(1e-3), std::log(30.0)));
    double lat = Uniform(-50, 50), lng = Uniform(-170, 170);
    Loops la = RandLoops(lat, lng, radius);
    Loops lb = RandLoops(lat + 0.5 * radius, lng + 0.3 * radius,
                         radius * std::exp(Uniform(std::log(0.1), 0)));
    auto a = Build(la), b = Build(lb);
    if (a == nullptr || b == nullptr) continue;
    ++row;

    // A pair can be visited more than once, so count distinct ones.
    std::set<std::pair<s2shapeutil::ShapeEdgeId, s2shapeutil::ShapeEdgeId>> crossings;
    s2shapeutil::VisitCrossingEdgePairs(
        a->index(), b->index(), s2shapeutil::CrossingType::ALL,
        [&](const s2shapeutil::ShapeEdge& x, const s2shapeutil::ShapeEdge& y, bool) {
          crossings.emplace(x.id(), y.id());
          return true;
        });
    PrintLoops(la);
    std::printf(",");
    PrintLoops(lb);
    std::printf(",%zu", crossings.size());
    S2Polygon r;
    r.set_s2debug_override(S2Debug::DISABLE);
    r.InitToIntersection(*a, *b);
    PrintResult(r);
    r.InitToUnion(*a, *b);
    PrintResult(r);
    r.InitToDifference(*a, *b);
    PrintResult(r);
    r.InitToSymmetricDifference(*a, *b);
    PrintResult(r);
    std::printf("\n");
  }
  PrintNestingRows();
  return 0;
}
