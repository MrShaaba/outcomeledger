import sys,unittest
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from server import calculate,fixture,normalize
class Tests(unittest.TestCase):
 def test_reconciliation(self):
  x=calculate(fixture());self.assertEqual(sum(t['totalMicros'] for t in x['tasks']),x['totalMicros']);self.assertEqual(x['directMicros']+x['overheadMicros'],x['totalMicros']);self.assertEqual(x['totalMicros'],115500001)
 def test_exact_duplicate(self):self.assertEqual(calculate(fixture('duplicate'))['totalMicros'],calculate(fixture())['totalMicros'])
 def test_pending_receipt(self):self.assertEqual(calculate(fixture('late'))['deferredMicros'],6000000)
 def test_reject_tab_injection(self):
  b=fixture();b['tasks'][0]['id']='x\tbad'
  with self.assertRaises(ValueError):normalize(b)
 def test_reject_float_and_naive_time(self):
  b=fixture();b['overheadMicros']=0.5
  with self.assertRaises(ValueError):normalize(b)
  b=fixture();b['asOf']='2026-12-03T12:00:00'
  with self.assertRaises(ValueError):normalize(b)
 def test_oversized_aggregate_rejected(self):
  b=fixture();event=b['events'][0];b['events']=[dict(event,id=f'cost-{i}',micros=1000000000000) for i in range(9001)]
  with self.assertRaisesRegex(ValueError,'Aggregate'):normalize(b)
 def test_no_success(self):self.assertIsNone(calculate(fixture('no-success'))['costPerSuccessMicros'])
if __name__=='__main__':unittest.main()
