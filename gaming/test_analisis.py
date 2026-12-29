import unittest
from memoria import windows, control, clean, read, OUT, IN


class Historical(unittest.TestCase):
    def test_edges(self):
        rows=list(range(1,16))
        self.assertEqual(windows(rows,8.701945,12.25745),([4,5,6,7,8],[9,10,11,12,13],[14,15]))
        self.assertEqual(windows(rows,0,1),([],[1],[2,3,4,5,6]))
        self.assertEqual(windows(rows,14.9,15.1),([10,11,12,13,14],[15],[]))

    def test_matching(self):
        rows=[dict(seg=i,ms_en_tiron=int(i==4)) for i in range(9)]
        found=control(rows,rows[:3],{0,1,2})
        self.assertTrue(clean(found))
        self.assertEqual([r['seg'] for r in found],[5,6,7])
        self.assertEqual(control(rows,rows[:5],{0,1,2,3,4}),[])

    def test_population(self):
        self.assertEqual(len(list(read(OUT/'fuentes.csv'))),79)
        self.assertEqual(len(list(read(OUT/'episodios.csv'))),73)
        self.assertEqual(len(list(read(IN/'segundos.csv'))),855)
        self.assertEqual(len(list(read(OUT/'congelamiento.csv'))),12)

    def test_pairs(self):
        seconds={(r['serie'],r['bloque'],int(r['seg'])):r for r in read(IN/'segundos.csv')}
        for r in read(OUT/'pares.csv'):
            n=int(r['n'])
            t=int(r['desde'])
            c=int(r['control_desde'])
            self.assertGreaterEqual(abs(t-c),n)
            for j in range(c,c+n):
                self.assertEqual(float(seconds[r['serie'],r['bloque'],j]['ms_en_tiron']),0)

    def test_held_out(self):
        examples=list(read(OUT/'ejemplos.csv'))
        for r in read(OUT/'umbrales.csv'):
            n=sum(x['escenario']==r['escenario'] and (x['serie'],x['bloque'])!=(r['serie'],r['bloque'])
                  and x[r['indicador']]!='' for x in examples)
            self.assertEqual(n,int(r['n']))

if __name__=='__main__':unittest.main()
