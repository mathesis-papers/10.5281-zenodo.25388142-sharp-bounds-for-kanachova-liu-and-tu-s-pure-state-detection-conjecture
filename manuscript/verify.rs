// Exact polynomial identities for the qubit--qutrit reconstruction.
// Variables x[2*r], x[2*r+1] are the real and imaginary parts of psi[r].
use std::collections::BTreeMap;
type Exp = [u8; 12];
#[derive(Clone, Default)]
struct P(BTreeMap<Exp, (i128, i128)>);
impl P {
    fn term(e: Exp, c: (i128, i128)) -> Self {
        let mut p = Self::default();
        if c != (0, 0) { p.0.insert(e, c); }
        p
    }
    fn var(i: usize, c: (i128, i128)) -> Self {
        let mut e = [0; 12]; e[i] = 1; Self::term(e, c)
    }
    fn add(&self, q: &Self) -> Self {
        let mut p = self.clone();
        for (e, c) in &q.0 {
            let a = p.0.entry(*e).or_default(); a.0 += c.0; a.1 += c.1;
        }
        p.0.retain(|_, c| *c != (0, 0)); p
    }
    fn scale(&self, k: i128) -> Self {
        Self(self.0.iter().filter_map(|(e,c)| {
            let v=(c.0*k,c.1*k); (v!=(0,0)).then_some((*e,v))
        }).collect())
    }
    fn sub(&self, q: &Self) -> Self { self.add(&q.scale(-1)) }
    fn conj(&self) -> Self { Self(self.0.iter().map(|(e,c)|(*e,(c.0,-c.1))).collect()) }
    fn mul(&self, q: &Self) -> Self {
        let mut p=Self::default();
        for (e,a) in &self.0 { for (f,b) in &q.0 {
            let g=std::array::from_fn(|i|e[i]+f[i]);
            let c=p.0.entry(g).or_default();
            c.0+=a.0*b.0-a.1*b.1; c.1+=a.0*b.1+a.1*b.0;
        }}
        p.0.retain(|_,c|*c!=(0,0)); p
    }
    fn abs2(&self) -> Self { self.conj().mul(self) }
    fn zero(&self) { assert!(self.0.is_empty(), "nonzero polynomial residual"); }
}
fn sum(xs: impl Iterator<Item=P>) -> P { xs.fold(P::default(), |a,b|a.add(&b)) }
fn main() {
    let z:[P;6]=std::array::from_fn(|r|P::var(2*r,(1,0)).add(&P::var(2*r+1,(0,1))));
    let eta:[P;6]=[z[5].conj().scale(-1),z[4].conj(),z[3].conj().scale(-1),
                  z[2].conj(),z[1].conj().scale(-1),z[0].conj()];
    let rho=|r:usize,c:usize| z[r].mul(&z[c].conj());
    // R2 = 2 M(rho); second-factor transpose, then conjugation by I tensor U.
    let r2=|r:usize,c:usize| {
        let (i,j,k,l)=(r/3,r%3,c/3,c%3);
        let s=|a:usize| if a==1 {1} else {-1};
        rho(r,c).add(&rho(3*i+2-l,3*k+2-j).scale(s(j)*s(l)))
    };
    let delta=sum((0..3).flat_map(|j|(j+1..3).map(move |k|(j,k))).map(|(j,k)|
        z[j].mul(&z[3+k]).sub(&z[k].mul(&z[3+j])).abs2()));
    let expectation=sum((0..6).map(|r|sum((0..6).map(|c|
        eta[r].conj().mul(&r2(r,c)).mul(&eta[c])))));
    expectation.add(&delta.scale(2)).zero();
    sum((0..6).map(|r|z[r].conj().mul(&eta[r]))).zero();
    sum(eta.iter().map(P::abs2)).sub(&sum(z.iter().map(P::abs2))).zero();
    let u2=sum((0..3).map(|j|z[j].abs2()));
    let v2=sum((3..6).map(|j|z[j].abs2()));
    let inner=sum((0..3).map(|j|z[j].conj().mul(&z[3+j])));
    delta.sub(&u2.mul(&v2).sub(&inner.abs2())).zero();
    for r in 0..6 { for c in 0..6 {r2(r,c).sub(&r2(c,r).conj()).zero();} }
    println!("PASS: exact expansion in 12 independent real variables");
    println!("expectation: eta* (2 M(rho)) eta + 2 Delta = 0");
    println!("orthogonality: psi* eta = 0");
    println!("norm: eta* eta = psi* psi");
    println!("Lagrange: Delta = ||u||^2 ||v||^2 - |u* v|^2");
    println!("Hermiticity: all 36 entries agree with the conjugate transpose");
}
