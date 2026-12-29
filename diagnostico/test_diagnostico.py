import math
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
import statistics
from procesar import ROOT, read, write, events, rust, affected
from reglas import evaluate,paired


class Adapter(unittest.TestCase):
    def run_events(self, inputs):
        with TemporaryDirectory() as tmp:
            path = Path(tmp) / "frames.csv"
            write(path, [dict(ProcessID=1, CPUStartQPC=i*100, FrameTime=100, **extra)
                         for i, extra in enumerate(inputs)])
            return events(path, dict(pid=1, hz=1000, pantalla=[100, 100, 20]),
                          dict(desde=0, hasta=1000, seg=1))

    def test_no_display(self):
        frames, stats, source = self.run_events([{}]*10)
        self.assertEqual((len(frames),source),(10,'inicio_CPU'))
        self.assertNotIn('descartados',stats)
        self.assertNotIn('generados',stats)

    def test_event_across_sample_boundaries(self):
        events=[dict(inicio_s=.5,duracion_ms=2500),dict(inicio_s=3.75,duracion_ms=500)]
        self.assertEqual(affected(events,4),[500,1000,1000,250])
        r=[dict(ms_en_tiron=100,disco_cola=4),dict(ms_en_tiron=0,disco_cola=1)]
        self.assertEqual(next(paired(r))['aumenta'],1)

    def test_no_trace(self):
        with TemporaryDirectory() as tmp:
            self.assertEqual(events(Path(tmp)/'missing.csv', dict(hz=1),
                                    dict(desde=0,hasta=1,seg=1))[2],'sin_traza')

    def test_counter_alone_cannot_confirm_a_bottleneck(self):
        evidence=evaluate([dict(cpu_pct='99', gpu_pct='99',ram_pct='99')]*30,[{}])
        self.assertTrue(all(x['confianza']=='insuficiente' for x in evidence))

    def test_gpu_fallback(self):
        evidence=evaluate([dict(motor_3d_pct='98')]*30,[dict(ms_gpu=10,media_ms=11)])
        self.assertEqual(next(x['confianza'] for x in evidence if x['area']=='GPU'),'alta')

    def test_unknown_generation(self):
        _, stats, _ = self.run_events([dict(DisplayedTime=100, DisplayLatency=0,FrameType='unknown')]*10)
        self.assertNotIn('generados',stats)

    def test_drop(self):
        frames, stats, source = self.run_events(
            [dict(DisplayedTime=200,DisplayLatency=0),dict(DisplayedTime='NA')]+
            [dict(DisplayedTime=100,DisplayLatency=0)]*8)
        self.assertEqual((len(frames),source,stats['descartados']),(9,'pantalla',1))
        self.assertNotIn('generados',stats)

    def test_multiple_chains(self):
        self.assertEqual(self.run_events([dict(SwapChainAddress=i%2) for i in range(10)])[2],
                         'cadena_ambigua')

    def test_partial_display(self):
        self.assertEqual(self.run_events([dict(DisplayedTime=60, DisplayLatency=0)]*10)[2],
                         'inicio_CPU')

    def test_missing(self):
        self.assertEqual(self.run_events([])[2], 'sin_datos_QPC')
        self.assertEqual(len(evaluate([{}],[{}])),10)
        self.assertTrue(all(x['confianza']=='insuficiente' for x in evaluate([{}],[{}])))

    def test_arbitrary_refresh(self):
        _, stats, source=self.run_events([dict(DisplayedTime=100,DisplayLatency=0)]*10)
        self.assertEqual((source,stats['doble_refresco_pct']), ('pantalla',100))

    def test_reference(self):
        blocks={}
        for r in read(ROOT/'mediciones/Fase3_1/visibles.csv'):
            blocks.setdefault(r['bloque'],[]).append((float(r['t_s']),float(r['ms'])))
        self.assertEqual((len(blocks),sum(map(len,blocks.values()))),(9,39387))
        for f in blocks.values():
            metrics,_,_=rust(f,60)
            ms=sorted(t for _,t in f)
            self.assertAlmostEqual(float(metrics['fps']),len(ms)/60)
            for k,q in [('p95_ms',.95),('p99_ms',.99),('p999_ms',.999)]:
                self.assertAlmostEqual(float(metrics[k]),ms[math.ceil(q*len(ms))-1])
            for k,d in [('low1',100),('low01',1000)]:
                self.assertAlmostEqual(float(metrics[k]),1000/statistics.mean(ms[-math.ceil(len(ms)/d):]))
            self.assertAlmostEqual(float(metrics['sd_ms']),statistics.pstdev(ms))

if __name__=='__main__':
    unittest.main()
