/*****************************************************************************
 *
 * This MobilityDB code is provided under The PostgreSQL License.
 * Copyright (c) 2020-2026, Université libre de Bruxelles and MobilityDB
 * contributors
 *
 * Permission to use, copy, modify, and distribute this software and its
 * documentation for any purpose, without fee, and without a written
 * agreement is hereby granted, provided that the above copyright notice and
 * this paragraph and the following two paragraphs appear in all copies.
 *
 * IN NO EVENT SHALL UNIVERSITE LIBRE DE BRUXELLES BE LIABLE TO ANY PARTY FOR
 * DIRECT, INDIRECT, SPECIAL, INCIDENTAL, OR CONSEQUENTIAL DAMAGES, INCLUDING
 * LOST PROFITS, ARISING OUT OF THE USE OF THIS SOFTWARE AND ITS DOCUMENTATION,
 * EVEN IF UNIVERSITE LIBRE DE BRUXELLES HAS BEEN ADVISED OF THE POSSIBILITY
 * OF SUCH DAMAGE.
 *
 * UNIVERSITE LIBRE DE BRUXELLES SPECIFICALLY DISCLAIMS ANY WARRANTIES,
 * INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY
 * AND FITNESS FOR A PARTICULAR PURPOSE. THE SOFTWARE PROVIDED HEREUNDER IS ON
 * AN "AS IS" BASIS, AND UNIVERSITE LIBRE DE BRUXELLES HAS NO OBLIGATIONS TO
 * PROVIDE MAINTENANCE, SUPPORT, UPDATES, ENHANCEMENTS, OR MODIFICATIONS.
 *
 *****************************************************************************/

#include <meos.h>
#include <meos_geo.h>
#include <meos_catalog.h>
#include <meos_cbuffer.h>
#include <meos_cellindex.h>
#include <meos_h3.h>
#include <meos_internal.h>
#include <meos_internal_geo.h>
#include <meos_json.h>
#include <meos_npoint.h>
#include <meos_pointcloud.h>
#include <meos_pose.h>
#include <meos_quadbin.h>
#include <meos_raster.h>
#include <meos_rgeo.h>
#include <meos_s2cell.h>
#include <pg_basetypes.h>
#include <pg_bool.h>
#include <pg_date.h>
#include <pg_float.h>
#include <pg_int.h>
#include <pg_interval.h>
#include <pg_numeric.h>
#include <pg_text.h>
#include <pg_time.h>
#include <pg_timestamp.h>
#include <pointcloud/hashtable.h>
#include <pointcloud/pc_api.h>
#include <pointcloud/pgsql_compat.h>
