#include <cstdio>
#include <memory>
#include "s2/s2loop.h"
#include "s2/s2polygon.h"
#include "s2/s2region_coverer.h"
int main(){S2Loop lf(S2Loop::kFull()),le(S2Loop::kEmpty());S2Polygon pe,pf(std::make_unique<S2Loop>(S2Loop::kFull()));S2Cell c(S2CellId::FromFacePosLevel(0,0,10));
 const S2Region* r[]={&lf,&le,&pf,&pe};const char*n[]={"loop full","loop empty","polygon full","polygon empty"};
 for(int i=0;i<4;++i){S2RegionCoverer cv;std::vector<S2CellId> f,b;cv.GetFastCovering(*r[i],&f);r[i]->GetCellUnionBound(&b);printf("%s contains=%d intersects=%d cover=%zu interior=%zu fast=%zu bound=%zu\n",n[i],r[i]->Contains(c),r[i]->MayIntersect(c),cv.GetCovering(*r[i]).size(),cv.GetInteriorCovering(*r[i]).size(),f.size(),b.size());}}
