"""Public version-2 supplied-stage and migration regressions."""
import contextlib
import hashlib
import io
import json
import os
from pathlib import Path
import shutil
import tempfile
import unittest
from unittest import mock

from test_runtime import CheckoutCase, RECORD
from fixtures.adapter import FixtureAdapter
from runtime import cli, dispatch, protocol, state, stages
from runtime.supervisor import HarnessObservation


class StageTests(CheckoutCase):
    def setUp(self):
        super().setUp()
        self.config = self.tmp / 'routing.json'
        self.config.write_text(json.dumps({'schema_version': 5,
            'long_running_coordinator': {'harness': 'claude', 'model': 'claude-opus-5[1m]', 'effort': 'high'},
            'harness_permissions': {'codex': {'sandbox': 'danger-full-access', 'approval': 'never'},
                                    'claude': {'permission_mode': 'plan'}},
            'models': {'mechanical': {'harness': 'codex', 'model': 'fixture'},
                       'focused': {'harness': 'codex', 'model': 'fixture'},
                       'general': {'harness': 'codex', 'model': 'fixture'},
                       'advanced': {'harness': 'codex', 'model': 'fixture'}}}))
        environment = dict(os.environ, WEFORGE_ROUTING_CONFIG=str(self.config))
        environment.pop('WEFORGE_INVOCATION', None)
        environment.pop('WEFORGE_ROLE', None)
        self.env = mock.patch.dict('os.environ', environment, clear=True)
        self.env.start()
        self.addCleanup(self.env.stop)

    def call(self, argv, plans=None, hooks=None, reported_effort=None, reported_model=None):
        out = io.StringIO()
        adapter = FixtureAdapter(plans or [[{'do':'submit', 'disposition':'continue'}]])
        if reported_effort is not None or reported_model is not None:
            adapter.observe = lambda events, returncode: HarnessObservation(
                session_id=f"fixture-{returncode}", reported_effort=reported_effort, reported_model=reported_model)
        with contextlib.redirect_stdout(out):
            code = cli.main(argv, adapters={'codex': adapter, 'claude': adapter}, hooks=hooks)
        return code, json.loads(out.getvalue())

    def stage(self, basis):
        return {'practice': 'plan-work', 'entry': {'text': 'Implement this concrete fixture stage'},
                'assignment': {'work': 'Advance fixture', 'return_condition': 'Checkpoint fixture'},
                'context': {}, 'route': {'schema_version': 4, 'tier': 'general', 'effort': 'high',
                    'reason': 'Concrete implementation', 'config_sha256': dispatch.read_menu().digest}, 'basis': basis}

    def start(self, plans=None, reported_effort=None, reported_model=None, **changes):
        _, discovery = self.call(['discover', '--workspace', str(self.ws), '--record', RECORD, '--json'])
        doc = {'schema_version': 2, 'workspace': str(self.ws), 'record': RECORD, 'unit': 'FIX-1',
               'authority': {'request': 'Ship fixture', 'endpoint': 'Verified fixture shipping'},
               'stage': self.stage(discovery['stage_basis'])}
        doc.update(changes)
        path = self.tmp / 'run.json'; path.write_text(json.dumps(doc))
        return self.call(['start', '--request', str(path)], plans,
                         reported_effort=reported_effort, reported_model=reported_model)

    def resume(self, result, plans=None, stage=None):
        path = self.tmp / 'stage.json'; path.write_text(json.dumps(stage or self.stage(result['stage_basis'])))
        return self.call(['resume', '--workspace', str(self.ws), '--body', result['body'],
                         '--run', result['run_id'], '--stage', str(path)], plans)

    def test_explicit_coordinators_and_ordinary_practice(self):
        for practice in ('orchestrate', 'converge', 'ship'):
            with self.subTest(practice=practice):
                _, discovery = self.call(['discover', '--workspace', str(self.ws), '--record', RECORD, '--json'])
                stage = self.stage(discovery['stage_basis'])
                stage['practice'] = practice
                stage['entry']['text'] = 'orchestrate converge mentioned in ordinary prose'
                if practice != 'ship':
                    del stage['route']['tier'], stage['route']['effort']
                code, result = self.start(stage=stage, plans=[[{'do': 'submit', 'disposition': 'fulfilled'}]])
                self.assertEqual(code, 0, result)
                run = state.Run(state.lookup_body(self.checkout, result['body']), result['run_id'])
                inv = state.read_invocation(run, result['receipt']['invocation_id']).data()
                self.assertEqual(inv['route']['practice'], practice)
                self.assertEqual(inv['route']['schema_version'], 4)
                if practice == 'ship':
                    self.assertEqual(inv['execution']['model'], 'fixture')
                    self.assertNotIn('assignment', inv['route'])
                else:
                    self.assertEqual(inv['execution']['model'], 'claude-opus-5[1m]')
                    self.assertEqual(inv['execution']['effort'], 'high')
                    self.assertEqual(inv['route']['assignment'], 'long_running_coordinator')
                    self.assertNotIn('tier', inv['route'])

    def test_context_model_mismatch_fails_and_retains_exact_observation(self):
        _, discovery = self.call(['discover', '--workspace', str(self.ws), '--record', RECORD, '--json'])
        stage = self.stage(discovery['stage_basis'])
        stage['practice'] = 'orchestrate'
        del stage['route']['tier'], stage['route']['effort']
        code, result = self.start(stage=stage, reported_model='claude-opus-5')
        self.assertEqual(code, 5, result)
        self.assertIsNone(result['disposition'])
        self.assertIn('served model differs', result['reason'])
        run = state.Run(state.lookup_body(self.checkout, result['body']), result['run_id'])
        inv = state.read_invocation(run, result['receipt']['invocation_id']).data()
        self.assertEqual(inv['execution']['model'], 'claude-opus-5[1m]')
        observation = json.loads(Path(inv['invocation_dir'], 'observation.json').read_text())
        self.assertEqual(observation['harness']['reported_model'], 'claude-opus-5')

    def test_coordinator_history_is_offline_and_tamper_evident(self):
        import copy
        from harnesses.claude import lifecycle
        _, discovery = self.call(['discover', '--workspace', str(self.ws), '--record', RECORD, '--json'])
        stage = self.stage(discovery['stage_basis'])
        stage['practice'] = 'orchestrate'
        del stage['route']['tier'], stage['route']['effort']
        code, result = self.start(stage=stage)
        self.assertEqual(code, 0, result)
        body = state.lookup_body(self.checkout, result['body'])
        run = state.Run(body, result['run_id'])
        invocation = state.read_invocation(run, result['receipt']['invocation_id']).data()
        original = Path(run.dir, state.REQUEST_FILE).read_bytes()
        self.config.unlink()
        with mock.patch.dict(lifecycle.MODEL_EFFORTS, {}, clear=True):
            protocol.parse_invocation(protocol.dumps(invocation))
            for command in ('inspect', 'discover', 'stop'):
                args = [command, '--workspace', str(self.ws)]
                args += ['--record', RECORD] if command == 'discover' else ['--body', body.body]
                if command != 'stop': args += ['--json']
                else: args += ['--run', run.run_id]
                code, report = self.call(args)
                self.assertEqual(code, 0, report)
        self.assertEqual(Path(run.dir, state.REQUEST_FILE).read_bytes(), original)
        for field, value in (('practice', 'converge'), ('assignment', 'other'),
                             ('coordinator_assignment', {'harness': 'claude', 'model': 'other', 'effort': 'high'}),
                             ('permissions', {'permission_mode': 'bypassPermissions'}),
                             ('config_sha256', '0' * 64)):
            bad = copy.deepcopy(invocation); bad['route'][field] = value
            with self.subTest(field=field), self.assertRaises(protocol.ProtocolError):
                protocol.parse_invocation(protocol.dumps(bad))
        bad = copy.deepcopy(invocation); bad['stage']['practice'] = 'converge'
        with self.assertRaises(protocol.ProtocolError): protocol.parse_invocation(protocol.dumps(bad))
        bad = copy.deepcopy(invocation); bad['execution']['effort'] = 'low'
        with self.assertRaises(protocol.ProtocolError): protocol.parse_invocation(protocol.dumps(bad))

    def test_coordinator_cannot_translate_inherited_restrictions(self):
        _, discovery = self.call(['discover', '--workspace', str(self.ws), '--record', RECORD, '--json'])
        stage = self.stage(discovery['stage_basis'])
        stage['restrictions'] = {'codex': {'approval': 'never'}}
        code, result = self.start(stage=stage)
        self.assertEqual(code, 0, result)
        coordinator = self.stage(result['stage_basis'])
        coordinator['practice'] = 'orchestrate'
        del coordinator['route']['tier'], coordinator['route']['effort']
        code, refused = self.resume(result, stage=coordinator)
        self.assertEqual(code, 2, refused)
        self.assertIn('no claude representation', refused['reason'])
        coordinator['restrictions'] = {'claude': {'permission_mode': 'bypassPermissions'}}
        code, refused = self.resume(result, stage=coordinator)
        self.assertEqual(code, 2, refused)
        self.assertIn('does not match', refused['reason'])
        coordinator['restrictions'] = {'claude': {'permission_mode': 'plan'}}
        code, resumed = self.resume(result, stage=coordinator)
        self.assertEqual(code, 0, resumed)
        run = state.Run(state.lookup_body(self.checkout, result['body']), result['run_id'])
        inv = state.read_invocation(run, resumed['receipt']['invocation_id']).data()
        self.assertEqual(inv['stage']['restrictions'],
                         {'codex': {'approval': 'never'}, 'claude': {'permission_mode': 'plan'}})

    def test_coordinator_unavailable_pair_or_executable_launches_nothing(self):
        from harnesses.claude import lifecycle
        _, discovery = self.call(['discover', '--workspace', str(self.ws), '--record', RECORD, '--json'])
        stage = self.stage(discovery['stage_basis'])
        stage['practice'] = 'converge'
        del stage['route']['tier'], stage['route']['effort']
        request = {'schema_version': 2, 'workspace': str(self.ws), 'record': RECORD, 'unit': 'FIX-1',
                   'authority': {'request': 'Ship fixture', 'endpoint': 'Verified shipping'}, 'stage': stage}
        path = self.tmp / 'unavailable.json'; path.write_text(json.dumps(request))
        for capabilities, message in (({}, 'no qualified'),
                                      ({'claude-opus-5[1m]': ('high',)}, 'not installed')):
            output = io.StringIO()
            with mock.patch.object(lifecycle, 'MODEL_EFFORTS', capabilities), contextlib.redirect_stdout(output):
                code = cli.main(['start', '--request', str(path)], adapters={
                    'claude': lifecycle.ClaudeAdapter(executable=str(self.tmp / 'missing-cli'))})
            report = json.loads(output.getvalue())
            self.assertEqual(code, 2, report)
            self.assertIn(message, report['reason'])
            self.assertEqual(report.get('launches', 0), 0)

    def test_route_three_config_five_is_worker_only(self):
        _, discovery = self.call(['discover', '--workspace', str(self.ws), '--record', RECORD, '--json'])
        stage = self.stage(discovery['stage_basis'])
        request = {'schema_version': 2, 'workspace': str(self.ws), 'record': RECORD, 'unit': 'FIX-1',
                   'authority': {'request': 'Ship fixture', 'endpoint': 'Verified shipping'}, 'stage': stage}
        _, _, resolved = stages.prepare_request(request)
        stored = resolved.data()
        del stored['stage']['practice']
        stored['stage']['route']['schema_version'] = 3
        stored['execution'], stored['route'] = dispatch.resolve_route(dispatch.read_menu(), stored['stage']['route'])
        with self.assertRaisesRegex(protocol.ProtocolError, 'pairing'):
            stages.validate_stored_request(stored)

    def test_fresh_stage_rejects_missing_practice_old_routes_and_wrong_shapes(self):
        _, discovery = self.call(['discover', '--workspace', str(self.ws), '--record', RECORD, '--json'])
        import copy
        valid = self.stage(discovery['stage_basis'])
        variants = []
        missing = copy.deepcopy(valid); del missing['practice']; variants.append(missing)
        for practice in ('', 'Orchestrate', 'orchestrate worker', 'orchestrate_', None):
            variants.append(dict(valid, practice=practice))
        variants.append(dict(valid, practice='orchestrate'))
        for version in (2, 3):
            old = copy.deepcopy(valid); del old['practice']; old['route']['schema_version'] = version
            if version == 2: old['route']['tier'] = 'established'
            variants.append(old)
        extra = copy.deepcopy(valid); extra['route']['assignment'] = 'long_running_coordinator'; variants.append(extra)
        no_tier = copy.deepcopy(valid); del no_tier['route']['tier']; variants.append(no_tier)
        for stage in variants:
            with self.subTest(stage=stage):
                code, result = self.start(stage=stage)
                self.assertEqual(code, 2, result)

    def test_one_stage_per_call_and_more_than_eight_stages(self):
        code, result = self.start()
        self.assertEqual(code, 0, result)
        run_id = result['run_id']
        for _ in range(9):
            self.assertEqual(result['launches'], 1)
            self.assertEqual(result['disposition'], 'continue')
            code, result = self.resume(result)
            self.assertEqual(code, 0, result)
            self.assertEqual(result['run_id'], run_id)
            self.assertNotIn('allowance', result)
        run = state.Run(state.lookup_body(self.checkout, result['body']), run_id)
        self.assertEqual(len([e for e in state.read_journal(run) if e['type']=='reservation']), 10)
        self.assertFalse(any(e['type']=='charge' or 'reserved_seconds' in e for e in state.read_journal(run)))

    def test_active_narrow_endpoint_survives_resume_and_completed_history_does_not_narrow_new_run(self):
        authority = {'request': 'Plan fixture only', 'endpoint': 'Reviewed implementation plan'}
        code, result = self.start(authority=authority)
        self.assertEqual(code, 0, result)
        body = state.lookup_body(self.checkout, result['body'])
        planning = state.Run(body, result['run_id'])
        original = state.read_request(planning)
        code, result = self.resume(result, [[{'do': 'submit', 'disposition': 'fulfilled'}]])
        self.assertEqual(code, 0, result)
        invocation = state.read_invocation(planning, result['receipt']['invocation_id'])
        self.assertEqual(invocation.data()['authority']['endpoint'], authority['endpoint'])
        self.assertEqual(state.read_request(planning), original)
        code, shipping = self.start()
        self.assertEqual(code, 0, shipping)
        self.assertEqual(shipping['body'], result['body'])
        self.assertNotEqual(shipping['run_id'], result['run_id'])
        new_run = state.Run(body, shipping['run_id'])
        self.assertEqual(state.read_request(new_run)['authority']['endpoint'], 'Verified fixture shipping')
        self.assertEqual(state.read_request(planning), original)

    def test_failure_returns_without_internal_recovery(self):
        code, result = self.start([[{'do':'exit', 'code':1}]])
        self.assertEqual(code, 5, result)
        self.assertEqual(result['launches'], 1)
        for _ in range(3):
            code, result = self.resume(result, [[{'do':'exit', 'code':1}]])
            self.assertEqual(code, 5, result)
            self.assertEqual(result['launches'], 1)

    def test_exposed_effort_mismatch_fails_and_retains_requested_and_served_values(self):
        code, result = self.start(
            [[{'do': 'submit', 'disposition': 'fulfilled'}]], reported_effort='low')
        self.assertEqual(code, 5, result)
        self.assertIn('served effort differs', result['reason'])
        run = state.Run(state.lookup_body(self.checkout, result['body']), result['run_id'])
        invocation = state.read_invocation(run, result['receipt']['invocation_id'])
        observation = json.loads(Path(invocation.invocation_dir, 'observation.json').read_text())
        self.assertEqual(invocation.data()['route']['effort'], 'high')
        self.assertEqual(observation['harness']['reported_effort'], 'low')

    def test_stale_selection_is_refused(self):
        code, result = self.start(); self.assertEqual(code, 0, result)
        stage = self.stage(result['stage_basis'])
        (self.ws / RECORD).write_text('changed after selection\n')
        code, rejected = self.resume(result, stage=stage)
        self.assertEqual(code, 2, rejected)
        self.assertIn('Stale', rejected['reason'])

    def test_fulfilled_run_needs_new_contract(self):
        code, result = self.start([[{'do':'submit', 'disposition':'fulfilled'}]])
        self.assertEqual(code, 0, result)
        code, rejected = self.resume(result)
        self.assertEqual(code, 2, rejected)
        code, fresh = self.start()
        self.assertEqual(code, 0, fresh)
        self.assertNotEqual(fresh['run_id'], result['run_id'])

    def test_v1_start_refused_with_migration(self):
        path = self.tmp / 'old.json'; path.write_text(json.dumps(self.request_doc()))
        code, result = self.call(['start', '--request', str(path)])
        self.assertEqual(code, 2)
        self.assertIn('Version-1 execution is retired', result['reason'])

    def test_limits_rejected(self):
        code, result = self.start(limits={'max_invocations':8})
        self.assertEqual(code, 2, result)
        self.assertIn('limits', result['reason'])

    def test_explicit_stop_between_stages_and_resume(self):
        code, result = self.start(); self.assertEqual(code, 0, result)
        code, stopped = self.call(['stop','--workspace',str(self.ws),'--body',result['body'],'--run',result['run_id']])
        self.assertEqual(code, 0, stopped)
        body = state.lookup_body(self.checkout, result['body'])
        self.assertTrue(stages.inspect_run(state.Run(body,result['run_id']))['stop_requested'])
        code, resumed = self.resume(result)
        self.assertEqual(code, 0, resumed)
        self.assertFalse(resumed['stop_requested'])

    def test_inspection_qualifies_a_stored_v2_running_reason(self):
        _, discovery = self.call(['discover', '--workspace', str(self.ws), '--record', RECORD, '--json'])
        request = {'schema_version': 2, 'workspace': str(self.ws), 'record': RECORD, 'unit': 'FIX-1',
                   'authority': {'request': 'Ship fixture', 'endpoint': 'Verified fixture shipping'},
                   'stage': self.stage(discovery['stage_basis'])}
        _, body, stored = stages.prepare_request(request)
        run = state.create_run(body, stored)
        status = dict(state.read_status(run), execution_status='running',
                      reason='Invocation fixture is running under a live supervisor')
        state.write_status(run, status)
        report = stages.inspect_run(run)
        self.assertEqual(report['execution_status'], 'running')
        self.assertIn('Recorded execution status is running', report['reason'])
        self.assertIn('does not verify a live supervisor', report['reason'])

    def test_stale_selection_at_gate_launches_no_effect(self):
        def change_record(_identity):
            (self.ws / RECORD).write_text('changed while stage was prepared')
        _, discovery = self.call(['discover','--workspace',str(self.ws),'--record',RECORD,'--json'])
        request = {'schema_version':2, 'workspace':str(self.ws),'record':RECORD,'unit':'FIX-1',
                   'authority':{'request':'Ship fixture','endpoint':'Verified shipping'},
                   'stage':self.stage(discovery['stage_basis'])}
        path=self.tmp/'race.json'; path.write_text(json.dumps(request))
        effect=self.tmp/'effect'
        code,result=self.call(['start','--request',str(path)],
                              [[{'do':'effect','path':str(effect)}]], hooks={'before_release':change_record})
        self.assertEqual(code,5,result)
        self.assertFalse(effect.exists())
        self.assertEqual(result['launches'],0)

    def test_old_tier_stage_route_is_refused_before_launch(self):
        _, discovery = self.call(['discover', '--workspace', str(self.ws), '--record', RECORD, '--json'])
        stage = self.stage(discovery['stage_basis'])
        stage['route'] = {'schema_version': 2, 'tier': 'established', 'effort': 'high',
                          'reason': 'Retained tier evidence cannot select fresh work.',
                          'config_sha256': dispatch.read_menu().digest}
        effect = self.tmp / 'old-tier-stage-effect'
        code, result = self.start([[{'do': 'effect', 'path': str(effect)},
                                    {'do': 'submit', 'disposition': 'continue'}]], stage=stage)
        self.assertEqual(code, 2, result)
        self.assertIn('route schema 4', result['reason'])
        self.assertIn('schema-5', result['reason'])
        self.assertFalse(effect.exists())
        self.assertNotIn('launches', result)

    def test_old_tier_run_inspects_stops_and_resumes_only_with_a_current_route(self):
        old_config = {
            'schema_version': 3,
            'models': {tier: {'harness': 'codex', 'model': 'historical-fixture-model'}
                       for tier in dispatch.LEGACY_TIERS},
            'harness_permissions': {
                'codex': {'sandbox': 'workspace-write', 'approval': 'never'},
            },
        }
        raw = protocol.dumps(old_config)
        digest = hashlib.sha256(raw).hexdigest()
        models, profiles, version, coordinator = dispatch._validate_config(protocol.loads(raw, 'historical fixture'))
        old_menu = dispatch.Menu(str(self.tmp / 'historical-routing.json'), digest, raw,
                                 models, profiles, version, coordinator)
        old_selection = {'schema_version': 2, 'tier': 'established', 'effort': 'high',
                         'reason': 'A retained fixture route.', 'config_sha256': digest}
        restrictions = {'codex': {'approval': 'never'}}
        old_execution, old_route = dispatch.resolve_historical_tier_route(
            old_menu, old_selection, restrictions)

        _, discovery = self.call(['discover', '--workspace', str(self.ws), '--record', RECORD, '--json'])
        fresh = {'schema_version': 2, 'workspace': str(self.ws), 'record': RECORD, 'unit': 'FIX-1',
                 'authority': {'request': 'Ship fixture', 'endpoint': 'Verified fixture shipping'},
                 'stage': self.stage(discovery['stage_basis'])}
        checkout, body, current = stages.prepare_request(fresh)
        stored = current.data()
        stored['stage'] = dict(stored['stage'], route=old_selection, restrictions=restrictions)
        del stored['stage']['practice']
        stored['execution'] = old_execution
        stored['route'] = old_route
        stored['routing_snapshot'] = {'raw_utf8': raw.decode('utf-8'), 'sha256': digest}
        stored['execution_restrictions'] = restrictions

        with mock.patch.object(dispatch, 'read_menu',
                               side_effect=AssertionError('historical validation read current menu')):
            self.assertEqual(stages.validate_stored_request(stored), stored)
        tampered = dict(stored, route=dict(stored['route'], model='tampered-historical-model'))
        with self.assertRaisesRegex(protocol.ProtocolError,
                                    'retained execution or route does not match'):
            stages.validate_stored_request(tampered)

        run = state.create_run(body, protocol.resolve_request(stored, checkout))
        original = Path(run.dir, state.REQUEST_FILE).read_bytes()
        with mock.patch.dict(os.environ, {'WEFORGE_ROUTING_CONFIG': str(self.tmp / 'missing-routing.json')},
                             clear=False):
            code, inspected = self.call(['inspect', '--workspace', str(self.ws), '--body', body.body,
                                         '--run', run.run_id, '--json'])
            self.assertEqual((code, inspected['run_id']), (0, run.run_id), inspected)
            code, discovered = self.call(['discover', '--workspace', str(self.ws), '--record', RECORD, '--json'])
            self.assertEqual((code, discovered['run_id']), (0, run.run_id), discovered)
            code, stopped = self.call(['stop', '--workspace', str(self.ws), '--body', body.body,
                                       '--run', run.run_id])
            self.assertEqual(code, 0, stopped)
        self.assertTrue(stages.inspect_run(run)['stop_requested'])

        fresh_stage = self.stage(stages.basis(body, run.run_id))
        path = self.tmp / 'current-resume-stage.json'
        path.write_text(json.dumps(fresh_stage))
        code, resumed = self.call(['resume', '--workspace', str(self.ws), '--body', body.body,
                                   '--run', run.run_id, '--stage', str(path)],
                                  [[{'do': 'submit', 'disposition': 'continue'}]])
        self.assertEqual(code, 0, resumed)
        invocation = state.read_invocation(run, resumed['receipt']['invocation_id']).data()
        self.assertEqual(invocation['stage']['route'], fresh_stage['route'])
        self.assertEqual(invocation['route']['schema_version'], 4)
        self.assertEqual(invocation['route']['config_schema_version'], 5)
        self.assertEqual(invocation['stage']['restrictions'], restrictions)
        self.assertEqual(Path(run.dir, state.REQUEST_FILE).read_bytes(), original)

    def test_unbounded_output_and_no_deadline_barrier(self):
        log = self.tmp/'barrier.jsonl'
        code,result=self.start([[{'do':'check-barrier','path':str(log)},
            {'do':'stdout','bytes':11*1024*1024}, {'do':'submit','disposition':'continue'}]])
        self.assertEqual(code,0,result)
        self.assertIsNone(json.loads(log.read_text())['barrier_deadline'])
        run=state.Run(state.lookup_body(self.checkout,result['body']),result['run_id'])
        inv=state.read_invocation(run,result['receipt']['invocation_id'])
        self.assertGreater(Path(inv.invocation_dir,'stdout.log').stat().st_size,10*1024*1024)
        self.assertNotIn('limits',inv.data()); self.assertNotIn('allowance',inv.data())

    def test_capture_failure_is_recorded_not_success(self):
        from runtime import supervisor
        with mock.patch.object(supervisor.Gated, '_capture', side_effect=OSError('fixture disk failure')):
            code, result = self.start([[{'do':'stdout','bytes':128}, {'do':'submit','disposition':'fulfilled'}]])
        self.assertEqual(code,5,result)
        self.assertIsNone(result['disposition'])
        self.assertIn('capture',result['reason'])

    def test_pending_answer_survives_failed_stage(self):
        question={'id':'Q1','text':'Choose fixture color','blocked_work':'color fixture'}
        code,result=self.start([[{'do':'submit','disposition':'await-decision','questions':[question]}]])
        self.assertEqual(code,0,result)
        answer={'id':'Q1','answer':'blue','source':'caller'}
        answers=self.tmp/'answers.json'; answers.write_text(json.dumps({'schema_version':1,'answers':[answer]}))
        stage=self.tmp/'answer-stage.json'; stage.write_text(json.dumps(self.stage(result['stage_basis'])))
        argv=['resume','--workspace',str(self.ws),'--body',result['body'],'--run',result['run_id'],
              '--stage',str(stage),'--answers',str(answers)]
        code,failed=self.call(argv,[[{'do':'exit','code':1}]])
        self.assertEqual(code,5,failed)
        self.assertEqual(failed['pending_answers'],[answer])
        self.assertEqual(failed['questions'],[question])
        code,resumed=self.resume(failed)
        self.assertEqual(code,0,resumed)
        run=state.Run(state.lookup_body(self.checkout,result['body']),result['run_id'])
        inv=state.read_invocation(run,resumed['receipt']['invocation_id'])
        self.assertEqual(inv.data()['answers'],[answer])
        self.assertEqual(resumed['pending_answers'],[])

    def test_v1_inspection_stop_and_explicit_migration_preserve_request(self):
        from runtime import ownership
        request=self.request()
        body=ownership.register(request)
        run=state.create_run(body,request)
        original=Path(run.dir,state.REQUEST_FILE).read_bytes()
        code,report=self.call(['inspect','--workspace',str(self.ws),'--body',body.body,'--json'])
        self.assertEqual(code,0,report)
        self.assertIn('migration',report)
        code,rejected=self.call(['resume','--workspace',str(self.ws),'--body',body.body,'--run',run.run_id])
        self.assertEqual(code,2,rejected)
        code,stopped=self.call(['stop','--workspace',str(self.ws),'--body',body.body,'--run',run.run_id])
        self.assertEqual(code,0,stopped)
        code,new=self.start(migration={'run_id':run.run_id,'summary':'No stage launched; no effects to reconcile',
                                      'evidence':[str(self.ws/RECORD)]})
        self.assertEqual(code,0,new)
        self.assertNotEqual(new['run_id'],run.run_id)
        self.assertEqual(Path(run.dir,state.REQUEST_FILE).read_bytes(),original)

    def test_run_restrictions_survive_stage_omission(self):
        _,discovery=self.call(['discover','--workspace',str(self.ws),'--record',RECORD,'--json'])
        stage=self.stage(discovery['stage_basis'])
        stage['restrictions']={'codex':{'approval':'never'}}
        code,result=self.start(stage=stage); self.assertEqual(code,0,result)
        code,result=self.resume(result); self.assertEqual(code,0,result)
        run=state.Run(state.lookup_body(self.checkout,result['body']),result['run_id'])
        inv=state.read_invocation(run,result['receipt']['invocation_id'])
        self.assertEqual(inv.data()['stage']['restrictions'],{'codex':{'approval':'never'}})

    def test_unsettled_native_worker_prevents_usable_fulfillment(self):
        question={'id':'Q1','text':'Choose fixture color','blocked_work':'color fixture'}
        code,first=self.start([[{'do':'submit','disposition':'await-decision','questions':[question]}]])
        self.assertEqual(code,0,first)
        answer={'id':'Q1','answer':'blue','source':'caller'}
        answers=self.tmp/'native-answers.json'; answers.write_text(json.dumps({'schema_version':1,'answers':[answer]}))
        stage=self.tmp/'native-stage.json'; stage.write_text(json.dumps(self.stage(first['stage_basis'])))
        argv=['resume','--workspace',str(self.ws),'--body',first['body'],'--run',first['run_id'],
              '--stage',str(stage),'--answers',str(answers)]
        code,result=self.call(argv,[[{'do':'native','harness':'codex','handle':'fixture-live-worker',
                                     'log':str(self.tmp/'native.jsonl')},
                                    {'do':'submit','disposition':'fulfilled'}]])
        self.assertEqual(code,3,result)
        self.assertIsNone(result['disposition'])
        self.assertEqual(result['receipt']['outcome'],'failed')
        self.assertEqual(result['pending_answers'],[answer])
        self.assertEqual(len(result['barriers']),1)
        barrier=result['barriers'][0]
        run=state.Run(state.lookup_body(self.checkout,result['body']),result['run_id'])
        inv=state.read_invocation(run,result['receipt']['invocation_id'])
        evidence=self.tmp/'native-terminal.json'
        evidence.write_text(json.dumps({'schema_version':1,'worker':barrier['id'],
            'harness':'codex','handle':'fixture-live-worker','terminal_status':'completed',
            'observed_by':'fixture harness','observation':'Exact fixture handle completed'}))
        code,settled=self.call(['worker','settle','--invocation',str(Path(inv.invocation_dir,'invocation.json')),
                               '--worker',barrier['id'],'--evidence',str(evidence)])
        self.assertEqual(code,0,settled)
        code,report=self.call(['inspect','--workspace',str(self.ws),'--body',result['body'],'--json'])
        self.assertEqual(report['execution_status'],'failed',report)
        self.assertEqual(report['barriers'],[])
        self.assertEqual(report['unsettled_attempts'],[])
        self.assertEqual(report['pending_answers'],[answer])
        code,recovered=self.resume(report)
        self.assertEqual(code,0,recovered)
        recovery_inv=state.read_invocation(run,recovered['receipt']['invocation_id'])
        self.assertEqual(recovery_inv.data()['answers'],[answer])
        self.assertEqual(recovered['pending_answers'],[])

    def test_discovery_after_registration_without_a_run_still_supplies_basis(self):
        _, discovery = self.call(['discover','--workspace',str(self.ws),'--record',RECORD,'--json'])
        doc={'schema_version':2,'workspace':str(self.ws),'record':RECORD,'unit':'FIX-1',
             'authority':{'request':'Ship fixture','endpoint':'Verified shipping'},
             'stage':self.stage(discovery['stage_basis'])}
        _, body, _ = stages.prepare_request(doc)
        self.assertIsNone(state.current_run_id(body))
        code, report = self.call(['discover','--workspace',str(self.ws),'--record',RECORD,'--json'])
        self.assertEqual(code,0,report)
        self.assertEqual(report['stage_basis'],discovery['stage_basis'])
        code,result=self.start()
        self.assertEqual(code,0,result)
        self.assertEqual(result['body'],body.body)
        self.assertEqual(len(state.read_registry(self.checkout)),1)


class HistoricalRouteEvidenceTests(unittest.TestCase):
    LEGACY_MODEL = "legacy-fixture-model-not-in-any-capability-table"

    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp(prefix="weforge historical route "))
        self.addCleanup(shutil.rmtree, self.tmp, ignore_errors=True)
        self.current_config = self.tmp / "current-routing.json"
        self.current_config.write_text(json.dumps({
            "schema_version": 4,
            "models": {tier: {"harness": "codex", "model": "current-menu-model"}
                       for tier in dispatch.TIERS},
            "harness_permissions": {
                "codex": {"sandbox": "workspace-write", "approval": "never"},
            },
        }))

    def retained_record(self):
        retained_config = {
            "schema_version": 2,
            "categories": [{
                "label": "legacy-category",
                "guidance": "A retained historical fixture route.",
                "backend": "codex",
                "model": self.LEGACY_MODEL,
                "effort": "high",
            }],
            "backend_permissions": {
                "codex": {"sandbox": "workspace-write", "approval": "never"},
            },
        }
        raw = protocol.dumps(retained_config)
        digest = hashlib.sha256(raw).hexdigest()
        snapshot_path = str(self.tmp / "retained-routing.json")
        selection = {"category": "legacy-category",
                     "reason": "The historical fixture retains its original category.",
                     "config_sha256": digest}
        permissions = {"sandbox": "workspace-write", "approval": "never"}
        assignment = dict(retained_config["categories"][0])
        execution = {"backend": "codex", "model": self.LEGACY_MODEL,
                     "effort": "high", "permissions": dict(permissions)}
        route = {
            "category": "legacy-category",
            "classification_reason": selection["reason"],
            "backend": "codex",
            "model": self.LEGACY_MODEL,
            "effort": "high",
            "permissions": dict(permissions),
            "permissions_evidence": "operator-configured backend permission profile supplied unchanged to the selected backend adapter",
            "restrictions": {},
            "category_assignment": assignment,
            "backend_permissions": {"codex": dict(permissions)},
            "config_path": snapshot_path,
            "config_sha256": digest,
            "config_schema_version": 2,
        }
        return {
            "stage": {"route": selection, "restrictions": {}},
            "execution": execution,
            "route": route,
            "routing_snapshot": {"raw_utf8": raw.decode("utf-8"), "sha256": digest},
        }

    def retained_tier_record(self):
        retained_config = {
            "schema_version": 3,
            "models": {tier: {"harness": "codex", "model": self.LEGACY_MODEL}
                       for tier in ("specified", "established", "open", "foundational")},
            "harness_permissions": {
                "codex": {"sandbox": "workspace-write", "approval": "never"},
            },
        }
        raw = protocol.dumps(retained_config)
        digest = hashlib.sha256(raw).hexdigest()
        snapshot_path = str(self.tmp / "retained-tier-routing.json")
        selection = {"schema_version": 2, "tier": "established", "effort": "high",
                     "reason": "The historical fixture retains its original tier.",
                     "config_sha256": digest}
        permissions = {"sandbox": "workspace-write", "approval": "never"}
        assignment = dict(retained_config["models"]["established"])
        execution = {"backend": "codex", "model": self.LEGACY_MODEL,
                     "effort": "high", "permissions": dict(permissions)}
        route = {
            "schema_version": 2,
            "tier": "established",
            "classification_reason": selection["reason"],
            "harness": "codex",
            "model": self.LEGACY_MODEL,
            "effort": "high",
            "permissions": dict(permissions),
            "permissions_evidence": "operator-configured backend permission profile supplied unchanged to the selected backend adapter",
            "restrictions": {},
            "tier_assignment": assignment,
            "harness_permissions": {"codex": dict(permissions)},
            "config_path": snapshot_path,
            "config_sha256": digest,
            "config_schema_version": 3,
        }
        return {
            "stage": {"route": selection, "restrictions": {}},
            "execution": execution,
            "route": route,
            "routing_snapshot": {"raw_utf8": raw.decode("utf-8"), "sha256": digest},
        }

    def menu_from_raw(self, raw, source):
        digest = hashlib.sha256(raw).hexdigest()
        categories, profiles, version, coordinator = dispatch._validate_config(
            protocol.loads(raw, "fixture routing"))
        return dispatch.Menu(str(source), digest, raw, categories, profiles, version, coordinator)

    def test_retained_schema_two_category_record_validates_without_current_state(self):
        from harnesses.claude import lifecycle as claude_lifecycle
        from harnesses.codex import lifecycle as codex_lifecycle

        record = self.retained_record()
        self.assertNotIn(self.LEGACY_MODEL, codex_lifecycle.MODEL_EFFORTS)
        self.assertNotIn(self.LEGACY_MODEL, claude_lifecycle.MODEL_EFFORTS)
        with mock.patch.dict(os.environ, {"WEFORGE_ROUTING_CONFIG": str(self.current_config)},
                             clear=False):
            with mock.patch.object(dispatch, "read_menu",
                                   side_effect=AssertionError("historical validation read current menu")):
                with mock.patch.dict(codex_lifecycle.MODEL_EFFORTS, {}, clear=True):
                    with mock.patch.dict(claude_lifecycle.MODEL_EFFORTS, {}, clear=True):
                        self.assertIsNone(stages.validate_route_evidence(record))

    def test_retained_schema_three_tier_record_uses_historical_reconstruction(self):
        record = self.retained_tier_record()
        with mock.patch.object(dispatch, "read_menu",
                               side_effect=AssertionError("historical validation read current menu")):
            with mock.patch.object(dispatch, "resolve_route",
                                   side_effect=AssertionError("historical validation used fresh resolution")):
                self.assertIsNone(stages.validate_route_evidence(record))

    def test_config_four_route_three_history_remains_valid_without_practice(self):
        menu = self.menu_from_raw(self.current_config.read_bytes(), self.current_config)
        selection = {'schema_version': 3, 'tier': 'general', 'effort': 'high',
                     'reason': 'Retained WM-17 stage', 'config_sha256': menu.digest}
        execution, route = dispatch.resolve_historical_tier_route(menu, selection)
        record = {'stage': {'route': selection, 'restrictions': {}}, 'execution': execution,
                  'route': route, 'routing_snapshot': {'raw_utf8': menu.raw.decode(), 'sha256': menu.digest}}
        self.current_config.unlink()
        with mock.patch.object(dispatch, 'read_menu', side_effect=AssertionError('live menu')):
            stages.validate_route_evidence(record)
        self.assertNotIn('practice', record['stage'])

    def test_mixed_tier_snapshot_pairs_are_rejected(self):
        old_record = self.retained_tier_record()
        old_menu = self.menu_from_raw(old_record["routing_snapshot"]["raw_utf8"].encode("utf-8"),
                                      self.tmp / "old-routing.json")
        new_menu = self.menu_from_raw(self.current_config.read_bytes(), self.current_config)
        old_selection = old_record["stage"]["route"]
        new_selection = {"schema_version": 3, "tier": "general", "effort": "high",
                         "reason": "A current fixture selection.",
                         "config_sha256": old_menu.digest}
        with self.assertRaisesRegex(dispatch.DispatchInput, "schema-3 routing snapshot"):
            dispatch.resolve_historical_tier_route(new_menu, old_selection)
        with self.assertRaisesRegex(dispatch.DispatchInput, "schema-4 routing snapshot"):
            dispatch.resolve_historical_tier_route(old_menu, new_selection)

    def test_retained_config_bytes_tampering_is_rejected_by_digest_diagnostic(self):
        record = self.retained_record()
        record["routing_snapshot"]["raw_utf8"] += " "
        with self.assertRaisesRegex(
                protocol.ProtocolError,
                "^retained routing configuration digest does not match its bytes$"):
            stages.validate_route_evidence(record)

    def test_retained_route_tampering_is_rejected_by_route_evidence_diagnostic(self):
        record = self.retained_record()
        record["route"]["model"] = "tampered-historical-model"
        with self.assertRaisesRegex(
                protocol.ProtocolError,
                "^retained execution or route does not match selected routing configuration$"):
            stages.validate_route_evidence(record)

    def test_retained_permissions_tampering_is_rejected_by_route_evidence_diagnostic(self):
        record = self.retained_record()
        record["route"]["permissions"] = dict(record["route"]["permissions"],
                                                approval="on-request")
        with self.assertRaisesRegex(
                protocol.ProtocolError,
                "^retained execution or route does not match selected routing configuration$"):
            stages.validate_route_evidence(record)

    def test_retained_execution_tampering_is_rejected_by_execution_evidence_diagnostic(self):
        record = self.retained_record()
        record["execution"] = dict(record["execution"], effort="low")
        with self.assertRaisesRegex(
                protocol.ProtocolError,
                "^retained execution or route does not match selected routing configuration$"):
            stages.validate_route_evidence(record)

    def test_legacy_selection_and_snapshots_are_read_only_not_launchable(self):
        record = self.retained_record()
        raw = record["routing_snapshot"]["raw_utf8"].encode("utf-8")
        retained_menu = self.menu_from_raw(raw, record["route"]["config_path"])
        selection = record["stage"]["route"]

        self.assertEqual(
            dispatch.resolve_historical_route(retained_menu, selection),
            (record["execution"], record["route"]))
        current_menu = self.menu_from_raw(self.current_config.read_bytes(), self.current_config)
        with self.assertRaisesRegex(dispatch.DispatchInput,
                                     r"route selection has unknown field\(s\): category"):
            dispatch.resolve_route(current_menu, selection)

        for version in (1, 2):
            with self.subTest(version=version):
                config = {
                    "schema_version": version,
                    "categories": [{
                        "label": "legacy-category",
                        "guidance": "A retained historical fixture route.",
                        "backend": "codex",
                        "model": self.LEGACY_MODEL,
                        "effort": "high",
                    }],
                }
                if version == 2:
                    config["backend_permissions"] = {
                        "codex": {"sandbox": "workspace-write", "approval": "never"},
                    }
                legacy_menu = self.menu_from_raw(
                    protocol.dumps(config), self.tmp / f"schema-{version}.json")
                with self.assertRaisesRegex(dispatch.DispatchInput,
                                             rf"uses schema {version}.*schema-4"):
                    dispatch.resolve_route(legacy_menu, selection)

        with self.assertRaisesRegex(dispatch.DispatchInput, "schema-1 or schema-2"):
            dispatch.resolve_historical_route(current_menu, selection)
