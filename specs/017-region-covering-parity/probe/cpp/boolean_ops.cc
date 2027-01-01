#include <cstdint>
#include <cstdio>
#include <cstring>
#include <iostream>
#include <memory>
#include <vector>
#include "s2/s2loop.h"
#include "s2/s2polygon.h"
#include "s2/s2error.h"
static std::unique_ptr<S2Loop> Rd(){int n;if(!(std::cin>>std::dec>>n))return nullptr;std::vector<S2Point> v;for(int i=0;i<n;++i){uint64_t u[3];double d[3];for(int k=0;k<3;++k){std::cin>>std::hex>>u[k];memcpy(&d[k],&u[k],8);}v.push_back(S2Point(d[0],d[1],d[2]));}return std::make_unique<S2Loop>(v,S2Debug::DISABLE);}
int main(){for(int i=0;;++i){auto a=Rd();if(!a)break;auto b=Rd();S2Error e;bool bad=a->FindValidationError(&e)||b->FindValidationError(&e);S2Polygon A(std::move(a),S2Debug::DISABLE),B(std::move(b),S2Debug::DISABLE),x,y,z;x.InitToIntersection(A,B);y.InitToUnion(A,B);z.InitToDifference(A,B);
 printf("%d%s",i,bad?" BAD":" ok");for(auto*p:{&x,&y,&z}){double ar=p->GetArea();printf(" %d:%.12g",p->num_loops(),ar);}puts("");}}
