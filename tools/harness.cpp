/* Offline SIGFM scorer: exact driver matcher on captured PGM frames.
 *
 *   g++ -O2 tools/harness.cpp driver/sigfm.cpp \
 *       $(pkg-config --cflags --libs opencv5) -o harness
 *   ./harness <N> enroll0.pgm .. enrollN-1.pgm  probe0.pgm probe1.pgm ..
 *   ./harness --loo frame0.pgm frame1.pgm ..
 *
 * Builds background (from the N enroll frames) and one template per enroll
 * frame, then prints the best score of each probe against all templates and
 * per-stage timing statistics. With --loo, runs leave-one-out across all frames.
 */
#include "../driver/sigfm.h"
#include <algorithm>
#include <chrono>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <string>
#include <vector>

static std::vector<uint16_t> read_pgm(const char *path)
{
  FILE *f = fopen(path, "r");
  if (!f) { fprintf(stderr, "cannot open %s\n", path); exit(1); }
  char magic[3] = {0};
  int w, h, mx;
  if (fscanf(f, "%2s %d %d %d", magic, &w, &h, &mx) != 4 || strcmp(magic, "P2")) {
    fprintf(stderr, "%s: not a P2 PGM\n", path); exit(1);
  }
  std::vector<uint16_t> px((size_t) w * h);
  for (size_t i = 0; i < px.size(); i++) {
    int v; if (fscanf(f, "%d", &v) != 1) { fprintf(stderr, "%s: short\n", path); exit(1); }
    px[i] = (uint16_t) v;
  }
  fclose(f);
  if (px.size() != SIGFM_PIXELS) {
    fprintf(stderr, "%s: %zu px, expected %d\n", path, px.size(), SIGFM_PIXELS); exit(1);
  }
  return px;
}

static double elapsed_ms(std::chrono::steady_clock::time_point a,
                         std::chrono::steady_clock::time_point b)
{
  return std::chrono::duration<double, std::milli>(b - a).count();
}

static int run_loo(int argc, char **argv)
{
  int n = argc - 2;
  if (n < 2) { fprintf(stderr, "usage: harness --loo frame0.pgm frame1.pgm ...\n"); return 2; }
  std::vector<std::vector<uint16_t>> frames;
  for (int i = 2; i < argc; i++) frames.push_back(read_pgm(argv[i]));

  double prep_ms = 0, ext_ms = 0, sc_ms = 0;
  int n_prep = 0, n_ext = 0, n_sc = 0;
  std::vector<int> scores;

  printf("# LOO across %d frames\n", n);
  for (int i = 0; i < n; i++) {
    std::vector<const uint16_t *> ptrs;
    for (int k = 0; k < n; k++) if (k != i) ptrs.push_back(frames[k].data());
    uint16_t bg[SIGFM_PIXELS];
    sigfm_median(ptrs.data(), n - 1, bg);

    uint8_t img[SIGFM_PIXELS];
    auto t0 = std::chrono::steady_clock::now();
    sigfm_prepare(bg, frames[i].data(), img);
    auto t1 = std::chrono::steady_clock::now();
    SigfmFeatures *pf = sigfm_extract(img);
    auto t2 = std::chrono::steady_clock::now();
    prep_ms += elapsed_ms(t0, t1); n_prep++;
    ext_ms += elapsed_ms(t1, t2); n_ext++;

    int best = 0, kp = sigfm_keypoints(pf);
    for (int j = 0; j < n; j++) {
      if (j == i) continue;
      uint8_t timg[SIGFM_PIXELS];
      auto s0 = std::chrono::steady_clock::now();
      sigfm_prepare(bg, frames[j].data(), timg);
      auto s1 = std::chrono::steady_clock::now();
      SigfmFeatures *tf = sigfm_extract(timg);
      auto s2 = std::chrono::steady_clock::now();
      int sc = sigfm_score(pf, tf, 1000);
      auto s3 = std::chrono::steady_clock::now();
      prep_ms += elapsed_ms(s0, s1); n_prep++;
      ext_ms += elapsed_ms(s1, s2); n_ext++;
      sc_ms += elapsed_ms(s2, s3); n_sc++;
      if (sc > best) best = sc;
      sigfm_free(tf);
    }
    sigfm_free(pf);
    scores.push_back(best);
    printf("%-28s score=%-4d keypoints=%d\n", argv[2 + i], best, kp);
  }
  std::sort(scores.begin(), scores.end());
  printf("# timing: prepare=%.2f ms/frame, extract=%.2f ms/frame, score=%.3f ms/pair | median=%d max=%d\n",
         prep_ms / n_prep, ext_ms / n_ext, sc_ms / n_sc, scores[scores.size() / 2], scores.back());
  return 0;
}

int main(int argc, char **argv)
{
  if (argc >= 2 && strcmp(argv[1], "--loo") == 0)
    return run_loo(argc, argv);

  if (argc < 4) { fprintf(stderr, "usage: harness <N> enroll... probe...\n       harness --loo frame...\n"); return 2; }
  int n = atoi(argv[1]);
  if (n < 1 || argc < 2 + n + 1) { fprintf(stderr, "bad N\n"); return 2; }

  std::vector<std::vector<uint16_t>> enroll;
  for (int i = 0; i < n; i++) enroll.push_back(read_pgm(argv[2 + i]));

  std::vector<const uint16_t *> ptrs;
  for (auto &e : enroll) ptrs.push_back(e.data());
  std::vector<uint16_t> bg(SIGFM_PIXELS);
  sigfm_median(ptrs.data(), n, bg.data());

  double prep_ms = 0, ext_ms = 0, sc_ms = 0;
  int n_prep = 0, n_ext = 0, n_sc = 0;

  std::vector<SigfmFeatures *> templates;
  for (auto &e : enroll) {
    uint8_t img[SIGFM_PIXELS];
    auto t0 = std::chrono::steady_clock::now();
    sigfm_prepare(bg.data(), e.data(), img);
    auto t1 = std::chrono::steady_clock::now();
    templates.push_back(sigfm_extract(img));
    auto t2 = std::chrono::steady_clock::now();
    prep_ms += elapsed_ms(t0, t1); n_prep++;
    ext_ms += elapsed_ms(t1, t2); n_ext++;
  }

  printf("# %d templates, %d probes\n", n, argc - 2 - n);
  for (int i = 2 + n; i < argc; i++) {
    auto p = read_pgm(argv[i]);
    uint8_t img[SIGFM_PIXELS];
    auto t0 = std::chrono::steady_clock::now();
    sigfm_prepare(bg.data(), p.data(), img);
    auto t1 = std::chrono::steady_clock::now();
    SigfmFeatures *pf = sigfm_extract(img);
    auto t2 = std::chrono::steady_clock::now();
    prep_ms += elapsed_ms(t0, t1); n_prep++;
    ext_ms += elapsed_ms(t1, t2); n_ext++;

    int best = 0, kp = sigfm_keypoints(pf);
    for (auto *tf : templates) {
      auto s0 = std::chrono::steady_clock::now();
      int s = sigfm_score(pf, tf, 1000);
      auto s1 = std::chrono::steady_clock::now();
      sc_ms += elapsed_ms(s0, s1); n_sc++;
      if (s > best) best = s;
    }
    sigfm_free(pf);
    printf("%-28s score=%-4d keypoints=%d\n", argv[i], best, kp);
  }
  printf("# timing: prepare=%.2f ms/frame, extract=%.2f ms/frame, score=%.3f ms/pair\n",
         prep_ms / n_prep, ext_ms / n_ext, n_sc ? sc_ms / n_sc : 0.0);
  for (auto *tf : templates) sigfm_free(tf);
  return 0;
}
