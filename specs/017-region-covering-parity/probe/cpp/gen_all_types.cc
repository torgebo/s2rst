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
  const char* kinds[]={"cap","rect","loop","poly","hole","line","cu","cell","point","union","inter","index","buf"};vector<unique_ptr<MutableS2ShapeIndex>> keep;
  for(int i=0;i<5200;++i){
    int k=i%13;double rad=exp(U(log(1e-5),log(0.8)));S2Point c=RP();
    unique_ptr<S2Region> r;printf("%s",kinds[k]);
    if(k==0){S1ChordAngle a{S1Angle::Radians(rad)};printf(" 1");P(c);printf(" %lx",bits(a.length2()));r=make_unique<S2Cap>(c,a);}
    else if(k==1){S2LatLng l(c);double h=rad*U(.1,1),w=min(3.0,rad*U(.1,3));auto q=S2LatLngRect::FromCenterSize(l,S2LatLng::FromRadians(h,w));printf(" 4 %lx %lx %lx %lx",bits(q.lat().lo()),bits(q.lat().hi()),bits(q.lng().lo()),bits(q.lng().hi()));r=make_unique<S2LatLngRect>(q);}
    else if(k==6){int n=1+g()%40;vector<S2CellId> ids;for(int j=0;j<n;++j){auto p=Ring(c,rad*U(0,1),3,0)[0];ids.push_back(S2CellId(p).parent(4+g()%20));}S2CellUnion u(ids);printf(" %zu",u.size());for(auto id:u)printf(" %lx",id.id());r=make_unique<S2CellUnion>(u);}
    else if(k==7){S2CellId id=S2CellId(c).parent(g()%25);printf(" 1 %lx",id.id());r=make_unique<S2Cell>(id);}
    else if(k==8){printf(" 1");P(c);r=make_unique<S2PointRegion>(c);}
    else if(k==9||k==10){auto v=Ring(c,rad,20,.3);S2Point c2=Ring(c,rad*.7,3,0)[1];S1ChordAngle a{S1Angle::Radians(rad*.8)};printf(" 20");for(auto&p:v)P(p);P(c2);printf(" %lx",bits(a.length2()));
      if(k==9){auto u=make_unique<S2RegionUnion>();u->Add(make_unique<S2Loop>(v));u->Add(make_unique<S2Cap>(c2,a));r=std::move(u);}
      else{vector<unique_ptr<S2Region>> x;x.push_back(make_unique<S2Loop>(v));x.push_back(make_unique<S2Cap>(c2,a));r=make_unique<S2RegionIntersection>(std::move(x));}}
    else if(k>=11){int n=3+g()%60;auto v=Ring(c,rad,n,.3);auto w=Ring(Ring(c,rad*2,3,0)[0],rad*.4,n,.3);printf(" %d",n);for(auto&p:v)P(p);for(auto&p:w)P(p);
      auto ix=make_unique<MutableS2ShapeIndex>();for(auto*q:{&v,&w}){ix->Add(make_unique<S2LaxPolygonShape>(vector<vector<S2Point>>{*q}));}
      S1ChordAngle a{S1Angle::Radians(rad*U(.01,1))};printf(" %lx",bits(a.length2()));
      if(k==11)r=make_unique<S2ShapeIndexRegion<S2ShapeIndex>>(ix.get());else r=make_unique<S2ShapeIndexBufferedRegion>(ix.get(),a);keep.push_back(std::move(ix));}
    else{int n=k==2||k==3?3+g()%200:20+g()%100;auto v=Ring(c,rad,n,k==5?.5:.3);
      printf(" %d",n);for(auto&p:v)P(p);
      if(k==2)r=make_unique<S2Loop>(v);else if(k==3)r=make_unique<S2Polygon>(make_unique<S2Loop>(v));else if(k==5)r=make_unique<S2Polyline>(v);
      else{auto h=Ring(c,rad*U(.02,.5),n,0);for(auto&p:h)P(p);vector<unique_ptr<S2Loop>> ls;ls.push_back(make_unique<S2Loop>(v));ls.push_back(make_unique<S2Loop>(h));r=make_unique<S2Polygon>(std::move(ls));}}
    S2RegionCoverer::Options o;int mcs[]={1,2,3,4,8,20,50,100,300};o.set_max_cells(i%3?mcs[g()%9]:8);
    int mod=1,mn=0,mx=30;if(i%3==2){mod=1+g()%3;mn=g()%4;mx=mn+3+g()%(28-mn);if(rad<.02){mn+=0;}}
    o.set_min_level(mn);o.set_max_level(mx);o.set_level_mod(mod);
    S2RegionCoverer cv(o);S2CellUnion a=cv.GetCovering(*r),b;if(k!=5&&k!=8)b=cv.GetInteriorCovering(*r);vector<S2CellId> f;cv.GetFastCovering(*r,&f);
    printf(" | %d %d %d %d |",o.max_cells(),mn,mx,mod);for(auto id:a)printf(" %lx",id.id());printf(" |");for(auto id:b)printf(" %lx",id.id());printf(" |");for(auto id:f)printf(" %lx",id.id());vector<S2CellId> bd;r->GetCellUnionBound(&bd);printf(" |");for(auto id:bd)printf(" %lx",id.id());printf(" |");
    for(int j=0;j<40;++j){S2Point p=Ring(c,rad*U(0,1.6),3,0)[g()%3];int lv=max(0,min(30,int(-log2(rad))+int(g()%7)-1));S2CellId id=S2CellId(p).parent(lv);S2Cell x(id);printf(" %lx:%d%d%d",id.id(),(int)r->Contains(x),(int)r->MayIntersect(x),(int)r->Contains(id.ToPoint()));}
    puts("");
  }}
