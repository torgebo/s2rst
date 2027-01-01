#include <cmath>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <memory>
#include <random>
#include <vector>
#include "s2/s2cap.h"
#include "s2/s2latlng_rect.h"
#include "s2/s2loop.h"
#include "s2/s2polygon.h"
#include "s2/s2polyline.h"
#include "s2/s2region_coverer.h"
#include "s2/s2cell_union.h"
#include "s2/s2cell.h"
#include "s2/s2point_region.h"
#include "s2/s2region_union.h"
#include "s2/s2region_intersection.h"
#include "s2/s2shape_index_region.h"
#include "s2/s2shape_index_buffered_region.h"
#include "s2/mutable_s2shape_index.h"
#include "s2/s2lax_polygon_shape.h"
using namespace std;
static uint64_t bits(double d){uint64_t u;memcpy(&u,&d,8);return u;}
static mt19937_64 g(20261231);
static double U(double a,double b){return a+(b-a)*(g()>>11)*0x1p-53;}
static S2Point RP(){double z=U(-1,1),t=U(-M_PI,M_PI),r=sqrt(1-z*z);return S2Point(r*cos(t),r*sin(t),z).Normalize();}
static vector<S2Point> Ring(S2Point c,double rad,int n,double wob){
  S2Point x=S2::Ortho(c),y=c.CrossProd(x).Normalize();vector<S2Point> v;double ph=U(0,6.28);
  for(int i=0;i<n;++i){double a=2*M_PI*i/n,r=rad*(1+wob*sin(5*a+ph));v.push_back((c*cos(r)+(x*cos(a)+y*sin(a))*sin(r)).Normalize());}return v;}
static void P(const S2Point&p){printf(" %lx %lx %lx",bits(p.x()),bits(p.y()),bits(p.z()));}
int main(){
 for(int i=0;i<3000;++i){double rad=exp(U(log(1e-5),log(0.5)));int n=3+g()%60;auto v=Ring(RP(),rad,n,.3);double br=min(1.5,rad*exp(U(log(.05),log(50))));
  MutableS2ShapeIndex ix;ix.Add(make_unique<S2LaxPolygonShape>(vector<vector<S2Point>>{v}));S1ChordAngle a{S1Angle::Radians(br)};
  printf("%d",n);for(auto&p:v)P(p);printf(" %lx |",bits(a.length2()));
  for(MutableS2ShapeIndex::Iterator it(&ix,S2ShapeIndex::BEGIN);!it.done();it.Next())printf(" %lx:%d",it.id().id(),it.cell().num_edges());
  vector<S2CellId> x,y;S2ShapeIndexRegion<S2ShapeIndex>(&ix).GetCellUnionBound(&x);S2ShapeIndexBufferedRegion(&ix,a).GetCellUnionBound(&y);
  printf(" |");for(auto q:x)printf(" %lx",q.id());printf(" |");for(auto q:y)printf(" %lx",q.id());puts("");}}
