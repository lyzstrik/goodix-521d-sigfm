/*
 * SIGFM matcher for the Goodix 27c6:521d (GF5298), see sigfm.h.
 *
 * This library is free software; you can redistribute it and/or
 * modify it under the terms of the GNU Lesser General Public
 * License as published by the Free Software Foundation; either
 * version 2.1 of the License, or (at your option) any later version.
 */

#include "sigfm.h"

#include <algorithm>
#include <cmath>
#include <cstring>
#include <set>
#include <utility>
#include <vector>

#include <opencv2/core.hpp>
#include <opencv2/features2d.hpp>
#include <opencv2/imgproc.hpp>

/* Active interior after cropping the sensor's 1-pixel dead guard border. */
#define INNER_WIDTH (SIGFM_WIDTH - 2)
#define INNER_HEIGHT (SIGFM_HEIGHT - 2)

/* Preprocessing parameters (sensor ridge period is ~9-12 px). */
#define LP_SIGMA 0.40
#define HP_SIGMA 5.0
#define LOCAL_VAR_SIGMA 8.0
#define NOISE_FLOOR_FRAC 0.35
#define CONTRAST 60.0

/* SIFT extraction on 2x-upscaled interior so DoG preserves tiny ridge detail. */
#define UPSCALE 2.0
#define SIFT_OCTAVE_LAYERS 3
#define SIFT_CONTRAST_THRESH 0.010
#define SIFT_EDGE_THRESH 35.0
#define SIFT_SIGMA 1.60
#define MIN_KP_SIZE 1.4f

/* Matcher and 2D rigid consensus parameters. */
#define MIN_MATCH 5
#define DISTANCE_MATCH 0.84
#define SCALE_MATCH 1.6
#define LENGTH_MATCH 0.07
#define MIN_EDGE_LEN 4.0
#define RIGID_TOL_PX 2.5
#define REFINE_RMS_MAX 1.5
#define KP_ORIENT_DEG 30.0

struct _SigfmFeatures
{
  std::vector<cv::KeyPoint> keypoints;
  cv::Mat                   descriptors;
};

namespace
{

struct CandidateMatch
{
  double x1;
  double y1;
  double x2;
  double y2;
  double d_ang;
  float  dist;
};

double
wrap_deg (double deg)
{
  while (deg > 180.0)
    deg -= 360.0;
  while (deg <= -180.0)
    deg += 360.0;
  return deg;
}

void
collect_ratio_matches (const SigfmFeatures *q, const SigfmFeatures *t,
                       bool swap_xy, std::vector<CandidateMatch> &out)
{
  std::vector<std::vector<cv::DMatch>> knn;

  cv::BFMatcher ().knnMatch (q->descriptors, t->descriptors, knn, 2);
  for (const auto &p : knn)
    {
      if (p.size () != 2 || !(p[0].distance < DISTANCE_MATCH * p[1].distance))
        continue;
      const cv::KeyPoint &kq = q->keypoints[p[0].queryIdx];
      const cv::KeyPoint &kt = t->keypoints[p[0].trainIdx];
      double lo = std::max (1e-6f, std::min (kq.size, kt.size));
      double hi = std::max (kq.size, kt.size);
      if (hi / lo > SCALE_MATCH)
        continue;
      if (!swap_xy)
        out.push_back ({ kq.pt.x, kq.pt.y, kt.pt.x, kt.pt.y,
                         wrap_deg ((double) kt.angle - (double) kq.angle),
                         p[0].distance });
      else
        out.push_back ({ kt.pt.x, kt.pt.y, kq.pt.x, kq.pt.y,
                         wrap_deg ((double) kq.angle - (double) kt.angle),
                         p[0].distance });
    }
}

void
rootsift_normalize (cv::Mat &descriptors)
{
  for (int r = 0; r < descriptors.rows; r++)
    {
      float *row = descriptors.ptr<float> (r);
      double l1 = 0.0;
      for (int c = 0; c < descriptors.cols; c++)
        l1 += std::fabs (row[c]);
      double inv = 1.0 / (l1 + 1e-12);
      for (int c = 0; c < descriptors.cols; c++)
        row[c] = (float) std::sqrt (std::max (0.0, row[c] * inv));
    }
}

} /* namespace */

void
sigfm_median (const uint16_t *const *frames, int n, uint16_t *out)
{
  if (n <= 0)
    return;

  std::vector<uint16_t> v (n);
  for (int i = 0; i < SIGFM_PIXELS; i++)
    {
      for (int k = 0; k < n; k++)
        v[k] = frames[k][i];
      std::sort (v.begin (), v.end ());

      /* Interquartile trimmed mean halves per-pixel background residual spikes
       * compared to a raw sample median while keeping 25% outlier rejection. */
      if (n < 4)
        {
          out[i] = (n % 2) ? v[n / 2] :
                   (uint16_t) ((v[n / 2 - 1] + v[n / 2] + 1) / 2);
        }
      else
        {
          int lo = n / 4;
          int hi = n - n / 4;
          long sum = 0;
          for (int k = lo; k < hi; k++)
            sum += v[k];
          out[i] = (uint16_t) ((sum + (hi - lo) / 2) / (hi - lo));
        }
    }
}

void
sigfm_prepare (const uint16_t *background, const uint16_t *frame,
               uint8_t *out)
{
  cv::Mat full (SIGFM_HEIGHT, SIGFM_WIDTH, CV_64F);
  for (int i = 0; i < SIGFM_PIXELS; i++)
    full.at<double> (i) = (double) background[i] - (double) frame[i];

  /* Crop the 1-px dead sensor guard ring before filtering so its 0 step never
   * smears into the tiny active area. */
  cv::Mat x = full (cv::Rect (1, 1, INNER_WIDTH, INNER_HEIGHT)).clone ();

  /* Suppress isolated 1-px FPN/background-residual spikes without smoothing ridges. */
  cv::GaussianBlur (x, x, cv::Size (0, 0), LP_SIGMA, LP_SIGMA,
                    cv::BORDER_REFLECT_101);

  /* Remove slow contact-pressure / dome gradients. */
  cv::Mat mean;
  cv::GaussianBlur (x, mean, cv::Size (0, 0), HP_SIGMA, HP_SIGMA,
                    cv::BORDER_REFLECT_101);
  x -= mean;

  /* Local RMS contrast normalization equalizes dry/light edges against firm
   * contact while a global floor stops empty-sensor regions amplifying noise. */
  cv::Scalar m, sd;
  cv::meanStdDev (x, m, sd);
  cv::Mat var;
  cv::GaussianBlur (x.mul (x), var, cv::Size (0, 0),
                    LOCAL_VAR_SIGMA, LOCAL_VAR_SIGMA, cv::BORDER_REFLECT_101);
  double floor_sd = NOISE_FLOOR_FRAC * sd[0] + 1e-6;

  cv::Mat inner (INNER_HEIGHT, INNER_WIDTH, CV_8U);
  for (int i = 0; i < INNER_WIDTH * INNER_HEIGHT; i++)
    {
      double lsd = std::max (std::sqrt (var.at<double> (i)), floor_sd);
      double v = 128.0 + x.at<double> (i) / lsd * CONTRAST;
      inner.at<uint8_t> (i) = (uint8_t) std::clamp (v, 0.0, 255.0);
    }

  /* Keep the stored template layout at 64x80 with clean reflected 1-px border. */
  cv::Mat padded;
  cv::copyMakeBorder (inner, padded, 1, 1, 1, 1, cv::BORDER_REFLECT_101);
  std::memcpy (out, padded.data, SIGFM_PIXELS);
}

SigfmFeatures *
sigfm_extract (const uint8_t *image)
{
  SigfmFeatures *f = new SigfmFeatures ();
  if (!image)
    return f;

  cv::Mat full (SIGFM_HEIGHT, SIGFM_WIDTH, CV_8U, (void *) image);
  cv::Mat inner = full (cv::Rect (1, 1, INNER_WIDTH, INNER_HEIGHT));
  cv::Mat upscaled;
  cv::resize (inner, upscaled, cv::Size (), UPSCALE, UPSCALE, cv::INTER_CUBIC);

  std::vector<cv::KeyPoint> raw_kps;
  cv::Mat raw_desc;
  cv::SIFT::create (0, SIFT_OCTAVE_LAYERS, SIFT_CONTRAST_THRESH,
                    SIFT_EDGE_THRESH, SIFT_SIGMA)
      ->detectAndCompute (upscaled, cv::noArray (), raw_kps, raw_desc);

  std::vector<int> keep;
  keep.reserve (raw_kps.size ());
  for (int i = 0; i < (int) raw_kps.size (); i++)
    {
      cv::KeyPoint kp = raw_kps[i];
      kp.pt.x /= (float) UPSCALE;
      kp.pt.y /= (float) UPSCALE;
      kp.size /= (float) UPSCALE;
      /* Drop sub-ridge high-frequency extrema caused by residual pixel noise. */
      if (kp.size < MIN_KP_SIZE)
        continue;
      f->keypoints.push_back (kp);
      keep.push_back (i);
    }

  if (!keep.empty () && !raw_desc.empty ())
    {
      f->descriptors.create ((int) keep.size (), raw_desc.cols, raw_desc.type ());
      for (int i = 0; i < (int) keep.size (); i++)
        raw_desc.row (keep[i]).copyTo (f->descriptors.row (i));
      rootsift_normalize (f->descriptors);
    }
  return f;
}

int
sigfm_keypoints (const SigfmFeatures *features)
{
  return features ? (int) features->keypoints.size () : 0;
}

void
sigfm_free (SigfmFeatures *features)
{
  delete features;
}

int
sigfm_score (const SigfmFeatures *a, const SigfmFeatures *b, int max_count)
{
  if (!a || !b || max_count <= 0)
    return 0;
  if ((int) a->keypoints.size () < MIN_MATCH ||
      (int) b->keypoints.size () < MIN_MATCH ||
      a->descriptors.rows < MIN_MATCH || b->descriptors.rows < MIN_MATCH)
    return 0;

  /* Union of bidirectional Lowe ratio matches improves partial-overlap recall;
   * sorting by descriptor distance enforces unique 1-to-1 correspondences. */
  std::vector<CandidateMatch> cand;
  collect_ratio_matches (a, b, false, cand);
  collect_ratio_matches (b, a, true, cand);
  std::sort (cand.begin (), cand.end (),
             [] (const CandidateMatch &u, const CandidateMatch &v)
             { return u.dist < v.dist; });

  std::set<std::pair<int, int>> used_a, used_b;
  std::vector<CandidateMatch> m;
  m.reserve (cand.size ());
  for (const auto &c : cand)
    {
      std::pair<int, int> pa { (int) std::nearbyint (c.x1 * 2.0),
                               (int) std::nearbyint (c.y1 * 2.0) };
      std::pair<int, int> pb { (int) std::nearbyint (c.x2 * 2.0),
                               (int) std::nearbyint (c.y2 * 2.0) };
      if (used_a.count (pa) || used_b.count (pb))
        continue;
      used_a.insert (pa);
      used_b.insert (pb);
      m.push_back (c);
    }
  if ((int) m.size () < MIN_MATCH)
    return 0;

  /* Find the largest 2D rigid consensus set across length- and orientation-
   * compatible match pairs, then refine via Kabsch to verify sub-ridge fit. */
  std::vector<int> best_inliers;
  double best_rms = 1e9;
  const double tol2 = RIGID_TOL_PX * RIGID_TOL_PX;

  for (size_t j = 0; j < m.size (); j++)
    for (size_t k = j + 1; k < m.size (); k++)
      {
        double v1x = m[j].x1 - m[k].x1, v1y = m[j].y1 - m[k].y1;
        double v2x = m[j].x2 - m[k].x2, v2y = m[j].y2 - m[k].y2;
        double l1 = std::hypot (v1x, v1y), l2 = std::hypot (v2x, v2y);

        if (l1 < MIN_EDGE_LEN || l2 < MIN_EDGE_LEN)
          continue;
        if (1.0 - std::min (l1, l2) / std::max (l1, l2) > LENGTH_MATCH)
          continue;

        double prod = l1 * l2;
        double s = std::clamp ((v1x * v2y - v1y * v2x) / prod, -1.0, 1.0);
        double c = std::clamp ((v1x * v2x + v1y * v2y) / prod, -1.0, 1.0);
        double ed = std::atan2 (s, c) * (180.0 / M_PI);
        if (std::fabs (wrap_deg (m[j].d_ang - ed)) > KP_ORIENT_DEG ||
            std::fabs (wrap_deg (m[k].d_ang - ed)) > KP_ORIENT_DEG)
          continue;

        double mx1 = 0.5 * (m[j].x1 + m[k].x1), my1 = 0.5 * (m[j].y1 + m[k].y1);
        double mx2 = 0.5 * (m[j].x2 + m[k].x2), my2 = 0.5 * (m[j].y2 + m[k].y2);
        std::vector<int> inl;
        for (size_t t = 0; t < m.size (); t++)
          {
            if (std::fabs (wrap_deg (m[t].d_ang - ed)) > KP_ORIENT_DEG)
              continue;
            double dx = m[t].x1 - mx1, dy = m[t].y1 - my1;
            double ex = c * dx - s * dy + mx2 - m[t].x2;
            double ey = s * dx + c * dy + my2 - m[t].y2;
            if (ex * ex + ey * ey <= tol2)
              inl.push_back ((int) t);
          }
        if ((int) inl.size () < MIN_MATCH)
          continue;

        /* Closed-form 2D Kabsch refinement on the candidate inlier set. */
        double cx1 = 0.0, cy1 = 0.0, cx2 = 0.0, cy2 = 0.0;
        for (int idx : inl)
          {
            cx1 += m[idx].x1;
            cy1 += m[idx].y1;
            cx2 += m[idx].x2;
            cy2 += m[idx].y2;
          }
        cx1 /= (double) inl.size ();
        cy1 /= (double) inl.size ();
        cx2 /= (double) inl.size ();
        cy2 /= (double) inl.size ();

        double num = 0.0, den = 0.0;
        for (int idx : inl)
          {
            double x1 = m[idx].x1 - cx1, y1 = m[idx].y1 - cy1;
            double x2 = m[idx].x2 - cx2, y2 = m[idx].y2 - cy2;
            num += x1 * y2 - y1 * x2;
            den += x1 * x2 + y1 * y2;
          }
        double norm = std::hypot (num, den);
        if (norm < 1e-9)
          continue;
        double rs = num / norm, rc = den / norm;
        double red = std::atan2 (rs, rc) * (180.0 / M_PI);

        std::vector<int> refined;
        double err2 = 0.0;
        for (int idx : inl)
          {
            if (std::fabs (wrap_deg (m[idx].d_ang - red)) > KP_ORIENT_DEG)
              continue;
            double dx = m[idx].x1 - cx1, dy = m[idx].y1 - cy1;
            double ex = rc * dx - rs * dy + cx2 - m[idx].x2;
            double ey = rs * dx + rc * dy + cy2 - m[idx].y2;
            double e2 = ex * ex + ey * ey;
            if (e2 <= tol2)
              {
                refined.push_back (idx);
                err2 += e2;
              }
          }
        if ((int) refined.size () < MIN_MATCH)
          continue;

        double rms = std::sqrt (err2 / (double) refined.size ());
        if (rms > REFINE_RMS_MAX)
          continue;
        if (refined.size () > best_inliers.size () ||
            (refined.size () == best_inliers.size () && rms < best_rms))
          {
            best_inliers = std::move (refined);
            best_rms = rms;
          }
      }

  if ((int) best_inliers.size () < MIN_MATCH)
    return 0;

  /* Count well-separated consistent edges inside the rigid consensus set and
   * return the number of geometrically consistent edge pairs. */
  int edges = 0;
  for (size_t a_i = 0; a_i < best_inliers.size (); a_i++)
    for (size_t b_i = a_i + 1; b_i < best_inliers.size (); b_i++)
      {
        int j = best_inliers[a_i], k = best_inliers[b_i];
        double l1 = std::hypot (m[j].x1 - m[k].x1, m[j].y1 - m[k].y1);
        double l2 = std::hypot (m[j].x2 - m[k].x2, m[j].y2 - m[k].y2);
        if (l1 >= MIN_EDGE_LEN && l2 >= MIN_EDGE_LEN &&
            1.0 - std::min (l1, l2) / std::max (l1, l2) <= LENGTH_MATCH)
          edges++;
      }

  long pairs = (long) edges * (edges - 1) / 2;
  return (int) std::min<long> (max_count, pairs);
}
