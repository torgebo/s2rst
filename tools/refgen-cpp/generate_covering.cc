// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 Torgeir Børresen <tb@starkad.no>
//
// Reference-vector generator for shape-index cells and for the bounds, cell tests and
// coverings of all 12 region types, using the C++ reference implementation
// (google/s2geometry) as the oracle. Emits CSV that core/tests/cpp_covering_diff.rs diffs
// the Rust implementation against (specs/017-region-covering-parity,
// contracts/reference-vectors.md). Deterministic (fixed seed). See
// tools/refgen-cpp/README.md.
//
// Every vertex is the centre of a leaf cell and is written as that cell's id, so that both
// sides start from the same bits and the file stays small. A list of more than 24 cells is
// written as "#count:hash".

#include <algorithm>
#include <cmath>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <memory>
#include <random>
#include <string>
#include <utility>
#include <vector>

#include "s2/mutable_s2shape_index.h"
#include "s2/s2cap.h"
#include "s2/s2cell.h"
#include "s2/s2cell_id.h"
#include "s2/s2cell_union.h"
#include "s2/s2latlng.h"
#include "s2/s2latlng_rect.h"
#include "s2/s2lax_polygon_shape.h"
#include "s2/s2lax_polyline_shape.h"
#include "s2/s2loop.h"
#include "s2/s2point_region.h"
#include "s2/s2point_vector_shape.h"
#include "s2/s2pointutil.h"
#include "s2/s2polygon.h"
#include "s2/s2polyline.h"
#include "s2/s2region_coverer.h"
#include "s2/s2region_intersection.h"
#include "s2/s2region_union.h"
#include "s2/s2shape_index_buffered_region.h"
#include "s2/s2shape_index_region.h"

namespace {

constexpr int kIndexRows = 600;
constexpr int kRegionRows = 650;
constexpr int kCoveringRows = 1300;
constexpr int kCellsPerRegion = 16;
constexpr size_t kMaxListed = 24;

std::mt19937_64 rng(0x434F5652ULL);  // "COVR"

// Uniform in [lo, hi). Written out because std::uniform_real_distribution differs between
// standard libraries.
double Uniform(double lo, double hi) {
  return lo + (hi - lo) * static_cast<double>(rng() >> 11) * 0x1p-53;
}
double LogUniform(double lo, double hi) {
  return std::exp(Uniform(std::log(lo), std::log(hi)));
}
int UniformInt(int lo, int hi) { return lo + static_cast<int>(rng() % (hi - lo + 1)); }

std::string Hex(uint64_t x) {
  char buf[17];
  std::snprintf(buf, sizeof buf, "%016llx", static_cast<unsigned long long>(x));
  return buf;
}
std::string Hex(double x) {
  uint64_t u;
  std::memcpy(&u, &x, sizeof u);
  return Hex(u);
}

S2Point Snap(const S2Point& p) { return S2CellId(p).ToPoint(); }
std::string Vertex(const S2Point& p) { return Hex(S2CellId(p).id()); }

using Chain = std::vector<S2Point>;
using Chains = std::vector<Chain>;

std::string Encode(const Chains& chains) {
  std::string s;
  for (size_t i = 0; i < chains.size(); ++i) {
    if (i > 0) s += '/';
    for (size_t j = 0; j < chains[i].size(); ++j) {
      if (j > 0) s += ';';
      s += Vertex(chains[i][j]);
    }
  }
  return s;
}

std::string Cells(const std::vector<S2CellId>& ids) {
  if (ids.size() > kMaxListed) {
    uint64_t h = 0xcbf29ce484222325ULL;  // 64-bit FNV-1a
    for (S2CellId id : ids) {
      for (int k = 0; k < 8; ++k) {
        h = (h ^ ((id.id() >> (8 * k)) & 0xff)) * 0x100000001b3ULL;
      }
    }
    return "#" + std::to_string(ids.size()) + ":" + Hex(h);
  }
  std::string s;
  for (size_t i = 0; i < ids.size(); ++i) {
    if (i > 0) s += ';';
    s += Hex(ids[i].id());
  }
  return s;
}

// A random centre. One in four lies next to a cube edge or corner, a pole or the
// antimeridian, where shapes span faces or their longitudes wrap.
S2Point RandCenter() {
  if (rng() % 4 == 0) {
    static const S2Point kSpecial[] = {
        S2Point(1, 1, 0),  S2Point(1, 0, -1), S2Point(1, 1, 1), S2Point(-1, 1, -1),
        S2Point(0, 0, 1),  S2Point(0, 0, -1), S2Point(-1, 0, 0), S2Point(-1, 0, 0.5)};
    S2Point jitter(Uniform(-1, 1), Uniform(-1, 1), Uniform(-1, 1));
    return (kSpecial[rng() % 8].Normalize() + LogUniform(1e-9, 1e-2) * jitter).Normalize();
  }
  double z = Uniform(-1, 1), t = Uniform(-M_PI, M_PI), r = std::sqrt(1 - z * z);
  return S2Point(r * std::cos(t), r * std::sin(t), z).Normalize();
}

// The point at `distance` from `center` in the direction `angle` (radians).
S2Point Offset(const S2Point& center, double distance, double angle) {
  S2Point x = S2::Ortho(center), y = center.CrossProd(x).Normalize();
  return (center * std::cos(distance) +
          (x * std::cos(angle) + y * std::sin(angle)) * std::sin(distance))
      .Normalize();
}

// A star-shaped, counter-clockwise ring whose radii lie within `wobble` of `radius`.
Chain Ring(const S2Point& center, double radius, int n, double wobble) {
  double phase = Uniform(0, 2 * M_PI);
  Chain v;
  for (int i = 0; i < n; ++i) {
    double a = 2 * M_PI * i / n;
    v.push_back(Snap(Offset(center, radius * (1 + wobble * std::sin(5 * a + phase)), a)));
  }
  return v;
}

std::unique_ptr<S2Polygon> MakePolygon(const Chains& chains) {
  std::vector<std::unique_ptr<S2Loop>> loops;
  for (const Chain& c : chains) {
    loops.push_back(std::make_unique<S2Loop>(c, S2Debug::DISABLE));
    if (!loops.back()->IsValid()) return nullptr;
  }
  auto p = std::make_unique<S2Polygon>();
  p->set_s2debug_override(S2Debug::DISABLE);
  p->InitNested(std::move(loops));
  return p->IsValid() ? std::move(p) : nullptr;
}

// ---------------------------------------------------------------------------------------
// Indexes: "P:" points, "L:" a polyline, "G:" a polygon, joined with '|'.

struct Index {
  std::string text;
  std::unique_ptr<MutableS2ShapeIndex> index = std::make_unique<MutableS2ShapeIndex>();

  void Add(char type, const Chains& chains) {
    if (!text.empty()) text += '|';
    text += type;
    text += ':';
    text += Encode(chains);
    if (type == 'P') {
      index->Add(std::make_unique<S2PointVectorShape>(chains[0]));
    } else if (type == 'L') {
      index->Add(std::make_unique<S2LaxPolylineShape>(chains[0]));
    } else {
      index->Add(std::make_unique<S2LaxPolygonShape>(chains));
    }
  }
};

Index RandIndex(int row, const S2Point& c, double radius) {
  Index x;
  if (row == 0) return x;  // the empty index
  auto near = [&] { return Offset(c, 2 * radius * Uniform(0, 1), Uniform(0, 2 * M_PI)); };
  x.Add('G', {Ring(c, radius, UniformInt(3, 40), 0.3)});
  if (row % 3 == 1) x.Add('G', {Ring(near(), radius * 0.3, UniformInt(3, 20), 0.3)});
  if (row % 4 == 1) {
    Chain points;
    for (int i = UniformInt(1, 12); i > 0; --i) points.push_back(Snap(near()));
    x.Add('P', {points});
  }
  if (row % 4 == 2) {
    Chain line;
    for (int i = UniformInt(2, 12); i > 0; --i) line.push_back(Snap(near()));
    x.Add('L', {line});
  }
  return x;
}

// ---------------------------------------------------------------------------------------
// Regions: a kind and its text.

const char* const kKinds[] = {"cap",  "rect",    "cell",  "cell_union",   "point", "polyline",
                              "loop", "polygon", "union", "intersection", "index", "buffered",
                              "polygon"};  // twice: with and without holes
constexpr int kNumKinds = 13;

struct Region {
  std::string kind, text;
  std::unique_ptr<S2Region> region;
  S2Point center;
  double radius = 0;
  Index index;  // must outlive `region`
};

std::string CapText(const S2Cap& c) { return Vertex(c.center()) + ";" + Hex(c.radius().length2()); }

// `turn` counts the rows of a kind; the first rows of the shapes are the special ones.
Region MakeRegion(int k, int turn) {
  Region r;
  r.kind = kKinds[k];
  double radius = r.radius = LogUniform(1e-6, 0.8);
  S2Point c = r.center = Snap(RandCenter());
  auto random_cap = [&](const S2Point& p, double rad) {
    return S2Cap(Snap(p), S1ChordAngle(S1Angle::Radians(rad)));
  };
  if (r.kind == "cap") {
    S2Cap cap = turn == 0   ? S2Cap::Empty()
                : turn == 1 ? S2Cap::Full()
                : turn == 2 ? S2Cap::FromPoint(c)
                            : random_cap(c, turn % 5 == 0 ? Uniform(1, 3.1) : radius);
    r.text = turn == 0 ? "empty" : turn == 1 ? "full" : CapText(cap);
    r.region = std::make_unique<S2Cap>(cap);
  } else if (r.kind == "rect") {
    S2LatLngRect q =
        turn == 0   ? S2LatLngRect::Empty()
        : turn == 1 ? S2LatLngRect::Full()
                    : S2LatLngRect::FromCenterSize(
                          S2LatLng(c), S2LatLng::FromRadians(radius * Uniform(0.1, 1),
                                                             radius * Uniform(0.1, 3)));
    r.text = Hex(q.lat().lo()) + ";" + Hex(q.lat().hi()) + ";" + Hex(q.lng().lo()) + ";" +
             Hex(q.lng().hi());
    r.region = std::make_unique<S2LatLngRect>(q);
  } else if (r.kind == "cell") {
    S2CellId id = S2CellId(c).parent(turn < 2 ? 30 * turn : UniformInt(0, 30));
    r.text = Hex(id.id());
    r.region = std::make_unique<S2Cell>(id);
  } else if (r.kind == "cell_union") {
    std::vector<S2CellId> ids;
    int base = std::clamp(static_cast<int>(-std::log2(radius)), 0, 25);
    for (int i = turn == 0 ? 0 : UniformInt(1, 20); i > 0; --i) {
      S2Point p = Offset(c, radius * Uniform(0, 1), Uniform(0, 2 * M_PI));
      ids.push_back(S2CellId(p).parent(base + UniformInt(0, 5)));
    }
    S2CellUnion u(ids);
    for (size_t i = 0; i < u.size(); ++i) r.text += (i > 0 ? ";" : "") + Hex(u.cell_id(i).id());
    r.region = std::make_unique<S2CellUnion>(u);
  } else if (r.kind == "point") {
    r.text = Vertex(c);
    r.region = std::make_unique<S2PointRegion>(c);
  } else if (r.kind == "polyline") {
    Chain v = Ring(c, radius, turn == 0 ? 2 : UniformInt(4, 40), 0.5);
    r.text = Encode({v});
    r.region = std::make_unique<S2Polyline>(v);
  } else if (r.kind == "loop") {
    if (turn < 2) {
      r.text = turn == 0 ? "empty" : "full";
      r.region = std::make_unique<S2Loop>(turn == 0 ? S2Loop::kEmpty() : S2Loop::kFull());
    } else {
      Chain v = Ring(c, radius, UniformInt(3, 40), 0.3);
      if (turn % 8 == 0) std::reverse(v.begin(), v.end());  // almost the whole sphere
      r.text = Encode({v});
      auto loop = std::make_unique<S2Loop>(v, S2Debug::DISABLE);
      if (loop->IsValid()) r.region = std::move(loop);
    }
  } else if (r.kind == "polygon") {
    Chains v;
    if (turn == 0) {
      r.text = k == 7 ? "empty" : "full";
      r.region = k == 7 ? std::make_unique<S2Polygon>()
                        : std::make_unique<S2Polygon>(std::make_unique<S2Loop>(S2Loop::kFull()));
      return r;
    }
    v.push_back(Ring(c, radius, UniformInt(3, 30), 0.3));
    if (k != 7) {  // with a hole, often far smaller than the cells of a covering
      v.push_back(Ring(c, radius * LogUniform(0.003, 0.5), UniformInt(3, 12), 0));
    } else if (turn % 3 == 0) {
      v.push_back(Ring(Offset(c, 3 * radius, 1), radius * 0.6, UniformInt(3, 12), 0.2));
    }
    r.text = Encode(v);
    r.region = MakePolygon(v);
  } else if (r.kind == "union" || r.kind == "intersection") {
    Chain v = Ring(c, radius, 12, 0.3);
    S2Cap cap = random_cap(Offset(c, 0.7 * radius, 2), 0.8 * radius);
    r.text = Encode({v}) + "|" + CapText(cap);
    auto loop = std::make_unique<S2Loop>(v, S2Debug::DISABLE);
    if (!loop->IsValid()) return r;
    std::vector<std::unique_ptr<S2Region>> members;
    members.push_back(std::move(loop));
    members.push_back(std::make_unique<S2Cap>(cap));
    if (r.kind == "union") {
      r.region = std::make_unique<S2RegionUnion>(std::move(members));
    } else {
      r.region = std::make_unique<S2RegionIntersection>(std::move(members));
    }
  } else {
    r.index = RandIndex(turn, c, radius);
    if (r.kind == "index") {
      r.text = r.index.text;
      r.region = std::make_unique<S2ShapeIndexRegion<S2ShapeIndex>>(r.index.index.get());
    } else {
      double buffer = turn == 1   ? 0
                      : turn == 2 ? M_PI
                                  : std::min(1.5, radius * LogUniform(0.05, 50));
      S1ChordAngle a(S1Angle::Radians(buffer));
      r.text = r.index.text + "@" + Hex(a.length2());
      r.region = std::make_unique<S2ShapeIndexBufferedRegion>(r.index.index.get(), a);
    }
  }
  return r;
}

// The regions of one section. Each kind takes its turn; invalid shapes are drawn again.
template <class Row>
void ForEachRegion(int rows, Row row) {
  for (int i = 0; i < rows; ++i) {
    Region r;
    do {
      r = MakeRegion(i % kNumKinds, i / kNumKinds);
    } while (r.region == nullptr);
    std::printf("%s,%s,", r.kind.c_str(), r.text.c_str());
    row(i, r);
    std::printf("\n");
  }
}

void IndexCells() {
  std::printf("# INDEX_CELLS\n");
  for (int i = 0; i < kIndexRows; ++i) {
    Index x = RandIndex(i, Snap(RandCenter()), LogUniform(1e-6, 0.8));
    std::vector<S2CellId> ids;
    std::string edges;
    for (MutableS2ShapeIndex::Iterator it(x.index.get(), S2ShapeIndex::BEGIN); !it.done();
         it.Next()) {
      if (!ids.empty()) edges += ';';
      ids.push_back(it.id());
      edges += std::to_string(it.cell().num_edges());
    }
    std::printf("%s,%s,%s\n", x.text.c_str(), Cells(ids).c_str(), edges.c_str());
  }
}

void RegionBounds() {
  std::printf("# REGION_BOUNDS\n");
  ForEachRegion(kRegionRows, [](int, const Region& r) {
    std::vector<S2CellId> ids;
    r.region->GetCellUnionBound(&ids);
    S2LatLngRect b = r.region->GetRectBound();
    std::printf("%s,%s;%s;%s;%s", Cells(ids).c_str(), Hex(b.lat().lo()).c_str(),
                Hex(b.lat().hi()).c_str(), Hex(b.lng().lo()).c_str(), Hex(b.lng().hi()).c_str());
  });
}

void RegionCellTests() {
  std::printf("# REGION_CELL_TESTS\n");
  ForEachRegion(kRegionRows, [](int, const Region& r) {
    int base = static_cast<int>(-std::log2(r.radius));
    for (int j = 0; j < kCellsPerRegion; ++j) {
      S2Point p = Offset(r.center, r.radius * Uniform(0, 1.6), Uniform(0, 2 * M_PI));
      S2CellId id = S2CellId(p).parent(std::clamp(base + UniformInt(-1, 5), 0, 30));
      S2Cell cell(id);
      std::printf("%s%s:%d%d", j > 0 ? ";" : "", Hex(id.id()).c_str(), r.region->Contains(cell),
                  r.region->MayIntersect(cell));
    }
  });
}

void Coverings() {
  std::printf("# COVERINGS\n");
  static const int kMaxCells[] = {1, 2, 3, 4, 8, 20, 50, 100, 300};
  ForEachRegion(kCoveringRows, [](int i, const Region& r) {
    S2RegionCoverer::Options o;
    int turn = i / kNumKinds;
    // A third of the rows have the default options but for max_cells.
    o.set_max_cells(turn < 3 ? 8 : kMaxCells[turn % 9]);
    if (turn >= 3 && turn % 3 != 0) {
      o.set_level_mod(1 + turn / 9 % 3);
      o.set_min_level(UniformInt(0, 4));
      o.set_max_level(UniformInt(o.min_level() + 3, 30));
    }
    // Upstream searches every cell that a polyline crosses, down to the maximum level.
    if (r.kind == "polyline") o.set_max_level(std::min(o.max_level(), 12));
    S2RegionCoverer coverer(o);
    std::vector<S2CellId> fast;
    coverer.GetFastCovering(*r.region, &fast);
    std::printf("%d;%d;%d;%d,%s,%s,%s", o.max_cells(), o.min_level(), o.max_level(),
                o.level_mod(), Cells(coverer.GetCovering(*r.region).cell_ids()).c_str(),
                Cells(coverer.GetInteriorCovering(*r.region).cell_ids()).c_str(),
                Cells(fast).c_str());
  });
}

}  // namespace

int main() {
  std::printf("# Generated by tools/refgen-cpp/generate_covering (oracle: google/s2geometry). "
              "Do not edit by hand.\n");
  IndexCells();
  RegionBounds();
  RegionCellTests();
  Coverings();
  return 0;
}
