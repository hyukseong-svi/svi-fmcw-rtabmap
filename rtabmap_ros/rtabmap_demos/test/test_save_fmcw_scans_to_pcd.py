# FMCW UPDATES
import queue
import struct
import sys
from pathlib import Path
from types import SimpleNamespace

import pytest

sys.path.insert(0, str(Path(__file__).parents[1] / 'scripts'))
import save_fmcw_scans_to_pcd as saver_module

SaveFmcwScansToPcd = saver_module.SaveFmcwScansToPcd


class TestLogger:
    def error(self, message):
        raise AssertionError(message)

    def debug(self, _message):
        pass


def test_saves_each_raw_scan_to_its_own_pcd(tmp_path):
    fields = [
        SimpleNamespace(name='x', datatype=7, count=1, offset=0),
        SimpleNamespace(name='y', datatype=7, count=1, offset=4),
        SimpleNamespace(name='z', datatype=7, count=1, offset=8),
        SimpleNamespace(name='radial_velocity', datatype=7, count=1, offset=12),
        SimpleNamespace(name='co_polarization', datatype=7, count=1, offset=16),
        SimpleNamespace(name='cross_polarization', datatype=7, count=1, offset=20),
        SimpleNamespace(name='CPR', datatype=7, count=1, offset=24),
        SimpleNamespace(name='time', datatype=7, count=1, offset=28),
        SimpleNamespace(name='intensity', datatype=2, count=1, offset=32),
    ]
    data = bytearray(72)
    struct.pack_into(
        '<ffffffffB', data, 0,
        float('nan'), 2.0, 3.0, -4.5, 0.5, 0.25, 0.125, 12.5, 17)
    struct.pack_into(
        '<ffffffffB', data, 36,
        4.0, 5.0, 6.0, 7.5, 0.75, 0.625, 0.375, 13.5, 23)
    cloud = SimpleNamespace(
        header=SimpleNamespace(stamp=SimpleNamespace(sec=12, nanosec=34)),
        fields=fields,
        point_step=36,
        width=2,
        height=1,
        row_step=72,
        data=data,
        is_bigendian=False,
    )
    saver = SaveFmcwScansToPcd.__new__(SaveFmcwScansToPcd)
    saver.output_dir = str(tmp_path)
    saver.next_index = 0
    saver.get_logger = lambda: TestLogger()

    saver.save_scan(cloud)
    saver.save_scan(cloud)

    files = sorted(tmp_path.glob('*.pcd'))
    assert len(files) == 2
    expected_data = struct.pack(
        '<ffffffffBffffffffB',
        float('nan'), 2.0, 3.0, -4.5, 0.5, 0.25, 0.125, 12.5, 17,
        4.0, 5.0, 6.0, 7.5, 0.75, 0.625, 0.375, 13.5, 23)
    expected_fields = (
        b'FIELDS x y z radial_velocity co_polarization cross_polarization '
        b'CPR time intensity\n')
    for path in files:
        header, payload = path.read_bytes().split(b'DATA binary\n', 1)
        assert b'POINTS 2\n' in header
        assert expected_fields in header
        assert payload == expected_data


def test_rejects_scans_missing_required_fmcw_fields():
    cloud = SimpleNamespace(
        fields=[SimpleNamespace(name='x', datatype=7, count=1, offset=0)],
        point_step=4,
        width=1,
        height=1,
        row_step=4,
        data=bytearray(4),
    )

    with pytest.raises(ValueError, match='missing FMCW per-point fields'):
        SaveFmcwScansToPcd.validate_cloud(cloud)


def test_reads_every_pointcloud_record_from_bag(monkeypatch):
    class FakeReader:
        def __init__(self):
            self.records = [
                ('/fmcw/points', b'first scan', 1),
                ('/imu', b'not a point cloud', 2),
                ('/fmcw/points', b'second scan', 3),
            ]
            self.record_index = 0

        def open(self, storage_options, converter_options):
            assert storage_options.uri == '/tmp/recording.mcap'
            assert storage_options.storage_id == 'mcap'
            assert converter_options.input_serialization_format == 'cdr'

        @staticmethod
        def get_all_topics_and_types():
            return [SimpleNamespace(
                name='/fmcw/points',
                type='sensor_msgs/msg/PointCloud2',
            )]

        def has_next(self):
            return self.record_index < len(self.records)

        def read_next(self):
            record = self.records[self.record_index]
            self.record_index += 1
            return record

    saver = SaveFmcwScansToPcd.__new__(SaveFmcwScansToPcd)
    #saver.mcap_path = '/tmp/recording.mcap'
    saver.mcap_path = '~/Documents/1223_FMCW_WaterTower_Continuous_TopOnly_0.mcap'
    saver.cloud_topic = '/fmcw/points'
    saver.scan_queue = queue.Queue()
    monkeypatch.setattr(saver_module, 'SequentialReader', FakeReader)
    monkeypatch.setattr(
        saver_module,
        'deserialize_message',
        lambda data, _message_type: data,
    )

    assert saver.read_mcap() == 2
    assert saver.scan_queue.get_nowait() == b'first scan'
    assert saver.scan_queue.get_nowait() == b'second scan'
