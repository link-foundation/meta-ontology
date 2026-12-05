# Guard against the Pages artifact lookup race and duplicate artifacts on reruns.
# See actions/deploy-pages issues 451 and 338.
require 'yaml'

def find_action(jobs, prefix)
  jobs.each do |name, job|
    step = job.fetch('steps', []).find { |entry| entry.fetch('uses', '').start_with?(prefix) }
    return [name, step] if step
  end
  abort "Missing #{prefix}"
end

jobs = YAML.safe_load_file(File.expand_path('../.github/workflows/release.yml', __dir__)).fetch('jobs')
upload_job, upload = find_action(jobs, 'actions/upload-pages-artifact@')
deploy_job, deploy = find_action(jobs, 'actions/deploy-pages@')
abort 'Immediate same-job lookup races artifact visibility' if upload_job == deploy_job
abort 'Deployment must wait for upload' unless Array(jobs.fetch(deploy_job).fetch('needs')).include?(upload_job)
artifact = upload.fetch('with').fetch('name')
abort 'Reruns must not create ambiguous artifact names' unless artifact.include?('github.run_attempt')
abort 'Upload must preserve its artifact name for deployment-only retries' unless artifact == jobs.fetch(upload_job).fetch('outputs', {})['artifact-name']
reference = "${{ needs.#{upload_job}.outputs.artifact-name }}"
abort 'Deployment-only retries must reuse the successful upload attempt' unless reference == deploy.fetch('with').fetch('artifact_name')
puts 'Pages delivery: dependent jobs and isolated rerun artifacts verified'
