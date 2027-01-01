#include <chrono>
#include <cmath>
#include <cstdio>
#include <memory>
#include <vector>
#include "s2/s2latlng.h"
#include "s2/s2loop.h"
#include "s2/s2polygon.h"
#include "s2/s2polyline.h"
#include "s2/s2region_coverer.h"
#include "s2/s2shape_index_region.h"
using Clk = std::chrono::steady_clock;
static double us(Clk::time_point a){return std::chrono::duration<double,std::micro>(Clk::now()-a).count();}
static std::vector<S2Point> Pts(int n){std::vector<S2Point> v;for(int i=0;i<n;++i){double a=2*M_PI*i/n;double r=5.0*(1.0+0.3*std::sin(5.0*a));v.push_back(S2LatLng::FromDegrees(20.0+r*std::sin(a),30.0+r*std::cos(a)).ToPoint());}return v;}
template<class F> double Time(F f){double best=1e300;auto t0=Clk::now();int k=0;while(k<3||(us(t0)<150000&&k<100000)){auto t=Clk::now();f();best=std::min(best,us(t));++k;}return best;}
int main(){
  for(int mc:{8,100}) for(int n:{100,1000,10000,100000}){
    auto p=Pts(n);
    S2RegionCoverer::Options o;o.set_max_cells(mc);S2RegionCoverer c(o);
    auto t=Clk::now();S2Polygon pg(std::make_unique<S2Loop>(p));double build=us(t);
    t=Clk::now();c.GetCovering(pg);double first=us(t);
    printf("c++ mc=%d n=%d construct us=%.1f\nc++ mc=%d n=%d polygon_first us=%.1f\n",mc,n,build,mc,n,first);
    S2Loop lp(p);S2Polyline pl(p);
    auto sr=MakeS2ShapeIndexRegion(&pg.index());
    auto run=[&](const char*name,const S2Region&r){size_t cells=c.GetCovering(r).size();size_t sink=0;double b=Time([&]{sink+=c.GetCovering(r).size();});printf("c++ mc=%d n=%d %s cells=%zu us=%.1f\n",mc,n,name,cells,b);if(!sink)puts("");};
    run("polygon",pg);run("loop",lp);run("polyline",pl);run("index_region",sr);
  }}
