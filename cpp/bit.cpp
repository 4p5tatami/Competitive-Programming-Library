#include <bit>
#include <concepts>
#include <vector>

using namespace std;

template<typename T>
concept Additive = requires(T a, T b){
    T{};
    { a += b } -> same_as<T&>;
    { a - b } -> same_as<T>;
};

template<Additive T>
class bit {

    vector<T> tree;
    int sz;

public:
    bit(int sz) : tree(sz + 1, T{}), sz(sz) {}

    void update(int idx, T val){
        while(idx <= sz){
            tree[idx] += val;
            idx += (idx & -idx);
        }
    }

    T query(int R){
        T ret = T{};
        while(R > 0){
            ret += tree[R];
            R -= (R & -R);
        }
        return ret;
    }

    T query(int L, int R){
        if(L > R) return T{};
        return query(R) - query(L - 1);
    }

    // Returns the first 1-based index with prefix sum >= k, or sz + 1.
    // Requires nondecreasing prefix sums.
    int lower_bound(const T& k) const
        requires copyable<T> and requires(const T& a, const T& b){
            { a < b } -> convertible_to<bool>;
        }
    {
        int idx = 0;
        T sum = T{};
        for(int step=bit_floor((unsigned)sz); step>0; step>>=1){
            if(step > sz - idx) continue;

            int j = idx + step;
            T cand = sum;
            cand += tree[j];
            if(cand < k){
                idx = j;
                sum = cand;
            }
        }
        return idx + 1;
    }
};
