#include "host.h"
#include "math_api.h"

ApiVector3::ApiVector3() = default;
ApiVector3::ApiVector3(float x, float y, float z) : x(x), y(y), z(z) {}
ApiVector3::operator const float *() const { return &x; }
ApiVector3::operator float *() { return &x; }
int ApiVector3::operator!=(const ApiVector3 &r) const { return x != r.x || y != r.y || z != r.z; }
ApiVector3 ApiVector3::operator+(const ApiVector3 &r) const { return {x + r.x, y + r.y, z + r.z}; }
ApiVector3 ApiVector3::operator-(const ApiVector3 &r) const { return {x - r.x, y - r.y, z - r.z}; }
ApiVector3 ApiVector3::operator*(float t) const { return {x * t, y * t, z * t}; }
ApiVector3 &ApiVector3::operator+=(const ApiVector3 &r) { return *this = *this + r; }
ApiVector3 &ApiVector3::operator-=(const ApiVector3 &r) { return *this = *this - r; }
ApiVector3 &ApiVector3::operator*=(float t) { return *this = *this * t; }
ApiVector3 &ApiVector3::operator/=(float t) { return *this *= 1.0f / t; }
ApiVector4::ApiVector4(float x, float y, float z, float w) : Vec4{x, y, z, w} {}
ApiVector4::operator float *() { return &x; }
ApiVector4 &ApiVector4::operator/=(float t) { return *apiScale4(this, this, 1.0f / t); }

float apiDot3(const ApiVector3 *a, const ApiVector3 *b) {
    return a->x * b->x + a->y * b->y + a->z * b->z;
}
float apiLength3(const ApiVector3 *v) { return sqrtf(apiDot3(v, v)); }
ApiVector3 *apiCross3(ApiVector3 *out, const ApiVector3 *a, const ApiVector3 *b) {
    *out = {a->y * b->z - a->z * b->y, a->z * b->x - a->x * b->z, a->x * b->y - a->y * b->x};
    return out;
}
ApiVector3 *apiInterpolate3(ApiVector3 *out, const ApiVector3 *a, const ApiVector3 *b, float t) {
    *out = *a + (*b - *a) * t;
    return out;
}
ApiVector3 *apiNormalize3(ApiVector3 *out, const ApiVector3 *v) {
    float length = apiLength3(v);
    *out = length ? *v * (1.0f / length) : ApiVector3(0, 0, 0);
    return out;
}
ApiVector4 *apiScale4(ApiVector4 *out, const ApiVector4 *v, float t) {
    *out = ApiVector4(v->x * t, v->y * t, v->z * t, v->w * t);
    return out;
}
ApiVector4 *apiNormalize4(ApiVector4 *out, const ApiVector4 *v) {
    float length = sqrtf(v->x * v->x + v->y * v->y + v->z * v->z + v->w * v->w);
    return apiScale4(out, v, length ? 1.0f / length : 0.0f);
}

// D3DX uses row vectors, translation in the last row and positive view Z.
ApiMatrix::ApiMatrix(float a, float b, float c, float d, float e, float f, float g, float h,
                     float i, float j, float k, float l, float m, float n, float o, float p)
    : Matrix4{{{{a,b,c,d}, {e,f,g,h}, {i,j,k,l}, {m,n,o,p}}}} {}
ApiMatrix::operator float *() { return &elements[0][0]; }
ApiMatrix &ApiMatrix::operator*=(const ApiMatrix &r) { return *apiMultiply(this, this, &r); }
ApiMatrix ApiMatrix::operator*(const ApiMatrix &r) const {
    ApiMatrix out;
    return *apiMultiply(&out, this, &r);
}
static Vec4 transform(const Vec4 &v, const Matrix4 &m) {
    Vec4 result;
    auto &a = m.elements;
    float *dst = &result.x;
    for (int i = 0; i < 4; ++i)
        dst[i] = v.x * a[0][i] + v.y * a[1][i] + v.z * a[2][i] + v.w * a[3][i];
    return result;
}
ApiVector3 *apiTransformCoord(ApiVector3 *out, const ApiVector3 *v, const Matrix4 *m) {
    Vec4 t = transform({v->x, v->y, v->z, 1}, *m);
    *out = {t.x / t.w, t.y / t.w, t.z / t.w};
    return out;
}
ApiVector4 *apiTransform4(ApiVector4 *out, const ApiVector4 *v, const Matrix4 *m) {
    static_cast<Vec4 &>(*out) = transform(*v, *m);
    return out;
}
ApiMatrix *apiMultiply(ApiMatrix *out, const ApiMatrix *a, const ApiMatrix *b) {
    ApiMatrix product;
    for (int i = 0; i < 4; ++i) product.rows[i] = transform(a->rows[i], *b);
    *out = product;
    return out;
}
ApiMatrix *apiTranspose(ApiMatrix *out, const ApiMatrix *in) {
    ApiMatrix matrix;
    for (int i = 0; i < 4; ++i)
        for (int j = 0; j < 4; ++j) matrix.elements[i][j] = in->elements[j][i];
    *out = matrix;
    return out;
}
ApiMatrix *apiInverse(ApiMatrix *out, float *determinant, const ApiMatrix *in) {
    auto &m = in->elements;
    ApiMatrix adj;
    for (int i = 0; i < 4; ++i) {
        int a = (i + 1) % 4, b = (i + 2) % 4, c = (i + 3) % 4;
        for (int j = 0; j < 4; ++j) {
            int x = (j + 1) % 4, y = (j + 2) % 4, z = (j + 3) % 4;
            float cofactor = m[a][x] * (m[b][y] * m[c][z] - m[b][z] * m[c][y])
                           - m[a][y] * (m[b][x] * m[c][z] - m[b][z] * m[c][x])
                           + m[a][z] * (m[b][x] * m[c][y] - m[b][y] * m[c][x]);
            adj.elements[j][i] = (i + j) & 1 ? -cofactor : cofactor;
        }
    }
    float det = 0;
    for (int i = 0; i < 4; ++i) det += m[0][i] * adj.elements[i][0];
    if (determinant) *determinant = det;
    if (!det) return nullptr;
    float inv = 1.0f / det;
    for (auto &row : adj.elements)
        for (auto &v : row) v *= inv;
    *out = adj;
    return out;
}
ApiMatrix *apiScaling(ApiMatrix *out, float x, float y, float z) {
    *out = ApiMatrix(x,0,0,0, 0,y,0,0, 0,0,z,0, 0,0,0,1);
    return out;
}
ApiMatrix *apiIdentity(ApiMatrix *out) { return apiScaling(out, 1, 1, 1); }
ApiMatrix *apiTranslation(ApiMatrix *out, float x, float y, float z) {
    apiIdentity(out);
    out->rows[3] = {x,y,z,1};
    return out;
}
ApiMatrix *apiRotateX(ApiMatrix *out, float angle) {
    float c = cosf(angle), s = sinf(angle);
    *out = ApiMatrix(1,0,0,0, 0,c,s,0, 0,-s,c,0, 0,0,0,1);
    return out;
}
ApiMatrix *apiRotateY(ApiMatrix *out, float angle) {
    float c = cosf(angle), s = sinf(angle);
    *out = ApiMatrix(c,0,-s,0, 0,1,0,0, s,0,c,0, 0,0,0,1);
    return out;
}
ApiMatrix *apiRotateZ(ApiMatrix *out, float angle) {
    float c = cosf(angle), s = sinf(angle);
    *out = ApiMatrix(c,s,0,0, -s,c,0,0, 0,0,1,0, 0,0,0,1);
    return out;
}
ApiMatrix *apiYawPitchRoll(ApiMatrix *out, float yaw, float pitch, float roll) {
    ApiMatrix x, y;
    apiRotateZ(out, roll);
    *out *= *apiRotateX(&x, pitch);
    *out *= *apiRotateY(&y, yaw);
    return out;
}
ApiMatrix *apiView(ApiMatrix *out, const ApiVector3 *eye, const ApiVector3 *target, const ApiVector3 *up) {
    ApiVector3 z = *target - *eye, x, y;
    apiNormalize3(&z, &z);
    apiCross3(&x, up, &z);
    apiNormalize3(&x, &x);
    apiCross3(&y, &z, &x);
    *out = ApiMatrix(x.x,y.x,z.x,0, x.y,y.y,z.y,0, x.z,y.z,z.z,0,
                     -apiDot3(&x,eye),-apiDot3(&y,eye),-apiDot3(&z,eye),1);
    return out;
}
ApiMatrix *apiPerspectiveOffCenter(ApiMatrix *out, float l, float r, float b, float t, float n, float f) {
    *out = ApiMatrix(2*n/(r-l),0,0,0, 0,2*n/(t-b),0,0,
                     (l+r)/(l-r),(t+b)/(b-t),f/(f-n),1, 0,0,n*f/(n-f),0);
    return out;
}
extern "C" ApiMatrix *apiOrtho(ApiMatrix *out, float w, float h, float n, float f) {
    apiScaling(out, 2/w, 2/h, 1/(f-n));
    out->rows[3].z = n/(n-f);
    return out;
}

ApiQuaternion::ApiQuaternion() = default;
ApiQuaternion *apiIdentityRotation(ApiQuaternion *out) {
    out->x = out->y = out->z = 0;
    out->w = 1;
    return out;
}
ApiQuaternion *apiMultiplyRotation(ApiQuaternion *out, const ApiQuaternion *a, const ApiQuaternion *b) {
    ApiQuaternion q;
    q.x = b->w*a->x + b->x*a->w + b->y*a->z - b->z*a->y;
    q.y = b->w*a->y - b->x*a->z + b->y*a->w + b->z*a->x;
    q.z = b->w*a->z + b->x*a->y - b->y*a->x + b->z*a->w;
    q.w = b->w*a->w - b->x*a->x - b->y*a->y - b->z*a->z;
    *out = q;
    return out;
}
ApiMatrix *apiRotationMatrix(ApiMatrix *out, const ApiQuaternion *q) {
    float x=q->x, y=q->y, z=q->z, w=q->w;
    *out = ApiMatrix(1-2*(y*y+z*z), 2*(x*y+w*z), 2*(x*z-w*y), 0,
                     2*(x*y-w*z), 1-2*(x*x+z*z), 2*(y*z+w*x), 0,
                     2*(x*z+w*y), 2*(y*z-w*x), 1-2*(x*x+y*y), 0, 0,0,0,1);
    return out;
}
ApiQuaternion *apiRotationFromMatrix(ApiQuaternion *out, const ApiMatrix *matrix) {
    auto &m = matrix->elements;
    float trace = m[0][0] + m[1][1] + m[2][2];
    if (trace > 0) {
        float s = sqrtf(1 + trace);
        out->w = s * 0.5f;
        s = 0.5f / s;
        out->x = (m[1][2] - m[2][1]) * s;
        out->y = (m[2][0] - m[0][2]) * s;
        out->z = (m[0][1] - m[1][0]) * s;
    } else {
        int i = m[1][1] > m[0][0] ? 1 : 0;
        if (m[2][2] > m[i][i]) i = 2;
        int j = (i+1)%3, k = (i+2)%3;
        float s = sqrtf(m[i][i] - m[j][j] - m[k][k] + 1);
        float v[3];
        v[i] = 0.5f * s;
        s = 0.5f / s;
        out->w = (m[j][k] - m[k][j]) * s;
        v[j] = (m[i][j] + m[j][i]) * s;
        v[k] = (m[i][k] + m[k][i]) * s;
        out->x = v[0];
        out->y = v[1];
        out->z = v[2];
    }
    return out;
}
extern "C" float acosf(float);
ApiQuaternion *apiSlerp(ApiQuaternion *out, const ApiQuaternion *a, const ApiQuaternion *b, float t) {
    float dot = a->x*b->x + a->y*b->y + a->z*b->z + a->w*b->w;
    float sign = dot < 0 ? -1.0f : 1.0f;
    dot *= sign;
    float u = 1 - t, v = t;
    if (1 - dot > 0.001f) {
        float angle = acosf(dot);
        float scale = 1.0f / sinf(angle);
        u = sinf(u * angle) * scale;
        v = sinf(v * angle) * scale;
    }
    v *= sign;
    out->x = u * a->x + v * b->x;
    out->y = u * a->y + v * b->y;
    out->z = u * a->z + v * b->z;
    out->w = u * a->w + v * b->w;
    return out;
}
