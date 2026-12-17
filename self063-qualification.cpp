// SELF-063 | g++ -std=c++17 -O3 -ffp-contract=off -fopenmp self063-qualification.cpp -o link063
// ./link063 > self063-results.json 2> self063-pairs.csv
// Use --pilot to reproduce the original one-refinement HOLD (exit 1).
// Read-only numerical experiment. Exit 1 on refusal. No external dependencies.
#include <algorithm>
#include <array>
#include <cmath>
#include <cstdio>
#include <map>
#include <vector>
#include <string>
using namespace std;
const double pi=acos(-1.), tau=2*pi, tol=1e-8;
constexpr int countF=169, levels=7; // 32 through 2048
struct V {
    double x,y,z;
    V operator+(V b) const {return {x+b.x,y+b.y,z+b.z};}
    V operator-(V b) const {return {x-b.x,y-b.y,z-b.z};}
    V operator*(double k) const {return {x*k,y*k,z*k};}
};
double dot(V a,V b){return a.x*b.x+a.y*b.y+a.z*b.z;}
V cross(V a,V b){return {a.y*b.z-a.z*b.y,a.z*b.x-a.x*b.z,a.x*b.y-a.y*b.x};}
struct Sample {V r,t;};
struct Circle {V center,e,d; double radius;};
using Grid=vector<Sample>;
using Family=array<Grid,levels>;
struct Fiber {Circle circle; Family grids[2];};
Fiber fibers[countF];
double offset(int i){return tau*(1+(137*i+31)%347)/349;}
void makeFiber(int i){
    double h=pi*(i/13+1)/28,p=tau*(i%13)/13,C=cos(h),S=sin(h);
    V e={C*cos(p),C*sin(p),S},d={-sin(p),cos(p),0};
    fibers[i].circle={d*(S/C),e,d,1/C};
    for(int pass=0;pass<2;++pass)for(int k=0;k<levels;++k){
        int n=32<<k;
        auto &g=fibers[i].grids[pass][k];
        g.reserve(n);
        for(int m=0;m<n;++m){
            double a=pass*offset(i)+tau*m/n;
            double x=C*cos(a),y=C*sin(a),u=S*cos(a-p),v=S*sin(a-p);
            V r=V{x,y,u}*(1/(1-v)),t=(V{-y,x,-v}+r*u)*(1/(1-v));
            g.push_back({r,t});
        }
    }
}
// Product trapezoid on the original complex phases. Use a wider outer sum.
double gauss(const Grid &a,const Grid &b){
    long double sum=0;
    for(auto &s:a){
        double row=0;
        for(auto &t:b){
            V r=s.r-t.r;
            double d=dot(r,r);
            row+=dot(r,cross(s.t,t.t))/(d*sqrt(d));
        }
        sum+=row;
    }
    return double(sum*pi/(a.size()*b.size()));
}
struct Estimate {double value,change; int n;};
bool pilot=false;
Estimate refine(const Family &a,const Family &b){
    bool stable=false;
    double last=gauss(a[0],b[0]);
    for(int k=1;k<levels;++k){
        double val=gauss(a[k],b[k]),delta=abs(val-last);
        if(!isfinite(delta))break;
        if(delta<tol && (pilot||stable))return {val,delta,32<<k};
        stable=delta<tol;
        last=val;
    }
    return {0,1,0}; // unresolved
}
// Intersect B with the plane of A, then retain only roots in the open disk.
// beta increases with phase since d beta / da = C / (1 - v) > 0.
// Return 99 for near tangency, a boundary hit or nonfinite geometry.
int disk(Circle A,Circle B){
    V normal=cross(A.e,A.d),w=B.center-A.center;
    double d=dot(normal,w),f=dot(normal,B.e)*B.radius,g=dot(normal,B.d)*B.radius;
    double r=hypot(f,g);
    if(!isfinite(r+d)||abs(r-abs(d))<1e-10)return 99;
    if(abs(d)>r)return 0;
    int total=0;
    for(int sign:{-1,1}){
        double q=atan2(g,f)+sign*acos(-d/r);
        V h=w+(B.e*cos(q)+B.d*sin(q))*B.radius;
        double edge=sqrt(dot(h,h))-A.radius,vel=g*cos(q)-f*sin(q);
        if(!isfinite(edge+vel)||abs(edge)<1e-10||abs(vel)<1e-10)return 99;
        if(edge<0)total+=vel>0?1:-1;
    }
    return total;
}
struct Pair {int a,b; Estimate base,shift; int ab,ba;};
struct Peak {
    double value=-1;int a=-1,b=-1;
    void add(double v,const Pair &p){if(v>value){value=v;a=p.a;b=p.b;}}
    void print(const char* name){printf("  \"%s\": {\"value\": %.17g, \"pair\": [%d, %d]},\n",name,value,a,b);}
};
int main(int argc,char **argv){
    pilot=argc==2&&string(argv[1])=="--pilot";
    if(argc!=1&&!pilot)return 2;
    vector<Pair> pairs;
    for(int a=0;a<countF;a++){
        makeFiber(a);
        for(int b=a+1;b<countF;b++)pairs.push_back({a,b,{},{},0,0});
    }
    #pragma omp parallel for num_threads(4) schedule(dynamic,8)
    for(int i=0;i<int(pairs.size());i++){
        auto &p=pairs[i];
        const auto &a=fibers[p.a],&b=fibers[p.b];
        p.base=refine(a.grids[0],b.grids[0]);
        p.shift=refine(a.grids[1],b.grids[1]);
        p.ab=disk(a.circle,b.circle);
        p.ba=disk(b.circle,a.circle);
    }
    Peak error,drift,change;
    map<int,int> grids;
    int passed=0,plus=0,minus=0,unresolved=0;
    fprintf(stderr,"a,b,base,shifted,n_base,n_shifted,delta_base,delta_shifted,disk_ab,disk_ba,pass\n");
    for(auto &p:pairs){
        auto a=p.base,b=p.shift;
        double e=max(abs(a.value-p.ab),abs(b.value-p.ab)),diff=abs(a.value-b.value);
        bool valid=a.n&&b.n&&abs(p.ab)==1&&p.ab==p.ba&&e<tol&&diff<tol;
        unresolved+=!a.n||!b.n||p.ab==99||p.ba==99;
        plus+=valid&&p.ab==1;minus+=valid&&p.ab==-1;
        passed+=valid;
        error.add(e,p);drift.add(diff,p);change.add(max(a.change,b.change),p);
        grids[a.n]++;grids[b.n]++;
        fprintf(stderr,"%d,%d,%.17g,%.17g,%d,%d,%.17g,%.17g,%d,%d,%d\n",p.a,p.b,a.value,b.value,a.n,b.n,a.change,b.change,p.ab,p.ba,int(valid));
    }
    // Reverse the orientation of one curve. Translate a copy far away for zero.
    auto A=fibers[0].circle,B=fibers[84].circle;
    auto rev=fibers[84].grids[0],far=rev;
    B.d=B.d*(-1);
    V move={40,0,0}; Circle Z=fibers[84].circle;Z.center=Z.center+move;
    for(auto &g:rev){
        reverse(g.begin(),g.end());
        for(auto &s:g)s.t=s.t*(-1);
    }
    for(auto &g:far)for(auto &s:g)s.r=s.r+move;
    auto reverseL=refine(fibers[0].grids[0],rev),zeroL=refine(fibers[0].grids[0],far);
    int rd=disk(A,B),zd=disk(A,Z);
    bool controls=reverseL.n&&zeroL.n&&abs(rd)==1&&rd==-disk(A,fibers[84].circle)
        &&abs(reverseL.value-rd)<tol&&zd==0&&abs(zeroL.value)<tol&&disk(A,A)==99;
    bool ok=controls&&passed==14196&&(plus==passed||minus==passed);
    printf("{\n  \"schema\": \"SELF-063/1\", \"status\": \"%s\",\n",ok?"PASS":"HOLD");
    printf("  \"consecutive_refinements_required\": %d,\n",pilot?1:2);
    printf("  \"source_commit\": \"84a45964854af32ccff58ccdb555e94fb79c7ed9\",\n");
    printf("  \"fibers\": 169, \"id\": \"13*j+k, zero-based\", \"shift_turns\": \"(1+((137*i+31) mod 347))/349\",\n");
    printf("  \"pairs\": %zu, \"passed\": %d, \"unresolved\": %d, \"positive\": %d, \"negative\": %d,\n",pairs.size(),passed,unresolved,plus,minus);
    printf("  \"tolerance\": 1e-8, \"integrals_by_final_grid_side\": {");
    for(auto [n,num]:grids)printf("%s\"%d\": %d",n==grids.begin()->first?"":", ",n,num);
    printf("},\n");
    error.print("max_abs_gauss_minus_disk");drift.print("max_abs_shift_minus_base");change.print("max_abs_last_refinement");
    printf("  \"controls\": {\"passed\": %s, \"reversed_gauss\": %.17g, \"reversed_disk\": %d, \"separated_gauss\": %.17g, \"separated_disk\": %d, \"coincident_disk_refused\": %s},\n",controls?"true":"false",reverseL.value,rd,zeroL.value,zd,disk(A,A)==99?"true":"false");
    printf("  \"scope\": \"Numerical geometry, two phase grids per pair. External finality HOLD.\"\n}\n");
    return !ok;
}
