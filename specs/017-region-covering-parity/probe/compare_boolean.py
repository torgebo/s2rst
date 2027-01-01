"""compare_boolean.py DIR: DIR/boolcpp.txt (boolean_ops.cc) against each DIR/qN.txt (queries.rs, built
on library copy N): 0 as released, 6 F5 only, 7 all fixes, 8 F8 only."""
import sys,struct
S=sys.argv[1]; f=lambda h:struct.unpack('>d',bytes.fromhex(h.zfill(16)))[0]
C=[l.split() for l in open(S+'/boolcpp.txt')]; print('invalid inputs per C++:',sum(c[1]=='BAD' for c in C))
for v in '0678':
    bad=[]
    for i,l in enumerate(open(f'{S}/q{v}.txt')):
        t=l.split()
        for k in range(3):
            n,h=t[-3+k].split(':'); cn,ca=C[i][2+k].split(':'); a=f(h)
            if n!=cn or abs(a-float(ca))>1e-9: bad.append((i,'IUD'[k],C[i][1],n,a,cn,float(ca)))
    print('v'+v,'boolean results differing from C++:',len(bad),'rows',len({b[0] for b in bad})); print(*bad[:3],sep='\n')
