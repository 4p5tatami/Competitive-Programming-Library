#include <concepts>
#include <numeric>

using namespace std;

// Searches half-open [l, r) with l <= r. Never evaluates p(r).
// For closed candidate range [l, r], pass (l, r + 1).
template<integral T, typename Pred>
requires (!same_as<T, bool>) and predicate<Pred&, T>
T first_true(T l, T r, Pred&& p){
    if(l >= r) return l;

    T m = midpoint(l, r);
    if(p(m)) return first_true(l, m, p);
    return first_true<T>(m + 1, r, p);
}
