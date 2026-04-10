#!/usr/bin/env python3
import argparse
import datetime as dt
import pathlib
import urllib.request


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description="Download recent Wikimedia pageviews hourly files")
    parser.add_argument("--hours", type=int, default=3, help="number of latest completed UTC hours")
    parser.add_argument("--out-dir", default="demo-data/wikimedia/raw", help="output directory")
    return parser.parse_args()


def build_url(ts: dt.datetime) -> str:
    stamp = f"{ts.year:04d}{ts.month:02d}{ts.day:02d}-{ts.hour:02d}0000"
    return f"https://dumps.wikimedia.org/other/pageviews/{ts.year:04d}/{ts.year:04d}-{ts.month:02d}/pageviews-{stamp}.gz"


def main() -> int:
    args = parse_args()
    out_dir = pathlib.Path(args.out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)

    now = dt.datetime.now(dt.timezone.utc).replace(minute=0, second=0, microsecond=0)
    for offset in range(1, args.hours + 1):
        hour_ts = now - dt.timedelta(hours=offset)
        stamp = f"{hour_ts.year:04d}{hour_ts.month:02d}{hour_ts.day:02d}-{hour_ts.hour:02d}0000"
        url = build_url(hour_ts)
        out_path = out_dir / f"pageviews-{stamp}.gz"
        print(f"downloading {url}")
        urllib.request.urlretrieve(url, out_path)
        print(f"wrote {out_path}")

    return 0


if __name__ == "__main__":
    raise SystemExit(main())
