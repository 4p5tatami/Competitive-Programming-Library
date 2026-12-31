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
};
