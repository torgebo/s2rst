// Random nested loops in random order: the loops' order, depth, parent and last descendant, as built, after Invert, and in the results of operations. Compared by nesting.rs.
#include <cstdio>
#include <random>
#include <algorithm>
#include "s2/s2polygon.h"
#include "s2/s2loop.h"
#include "s2/s2latlng.h"
#include "s2/s2cell_id.h"
std::mt19937_64 rng(10); double U(double a,double b){return a+(b-a)*(rng()>>11)*0x1p-53;}
using V=std::vector<S2Point>;
V sq(double la,double ln,double h){V v;double c[4][2]={{-h,-h},{-h,h},{h,h},{h,-h}};for(auto&x:c)v.push_back(S2CellId(S2LatLng::FromDegrees(la+x[0],ln+x[1])).ToPoint());return v;}
void nest(std::vector<V>&o,double la,double ln,double h,int d){o.push_back(sq(la,ln,h));if(d==0)return;int k=rng()%3;for(int i=0;i<k;++i)nest(o,la+(i?0.45:-0.45)*h,ln+(i?0.45:-0.45)*h,h*U(0.2,0.4),d-1);}
std::vector<V> make(double la){std::vector<V> o;int s=1+rng()%4;for(int i=0;i<s;++i)nest(o,la+U(-2,2),-30+20*i+U(-2,2),U(2,7),rng()%4);for(size_t i=o.size()-1;i>0;--i)std::swap(o[i],o[rng()%(i+1)]);return o;}
std::unique_ptr<S2Polygon> poly(const std::vector<V>&l){std::vector<std::unique_ptr<S2Loop>> v;for(auto&x:l)v.push_back(std::make_unique<S2Loop>(x,S2Debug::DISABLE));auto p=std::make_unique<S2Polygon>();p->set_s2debug_override(S2Debug::DISABLE);p->InitNested(std::move(v));return p;}
void show(const S2Polygon&p){printf("|");for(int i=0;i<p.num_loops();++i){uint64_t m=~0ull;for(int j=0;j<p.loop(i)->num_vertices();++j)m=std::min<uint64_t>(m,S2CellId(p.loop(i)->vertex(j)).id());printf("%s%016llx:%d:%d:%d",i?";":"",(unsigned long long)m,p.loop(i)->depth(),p.GetParent(i),p.GetLastDescendant(i));}}
int main(){for(int r=0;r<2000;++r){auto a=make(0),b=make(U(-3,3));auto pa=poly(a),pb=poly(b);if(!pa->IsValid()||!pb->IsValid()){--r;continue;}
 for(auto*x:{&a,&b}){if(x==&b)printf(",");for(size_t i=0;i<x->size();++i){for(int j=0;j<4;++j)printf("%s%016llx",j?";":i?"/":"",(unsigned long long)S2CellId((*x)[i][j]).id());}}
 show(*pa);S2Polygon q;q.set_s2debug_override(S2Debug::DISABLE);q.InitToIntersection(*pa,*pb);show(q);q.InitToUnion(*pa,*pb);show(q);q.InitToDifference(*pa,*pb);show(q);pa->Invert();show(*pa);printf("\n");}}
